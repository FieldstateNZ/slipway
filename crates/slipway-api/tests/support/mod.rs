//! The integration-test harness: a real Postgres, the real router.
//!
//! Two decisions worth knowing before writing a test with this.
//!
//! **A real database, not a fake repository.** Every rule in this service is enforced
//! by SQL running inside a transaction — cascades, row locks, the completion rules,
//! `IS DISTINCT FROM` on a reorder. A mocked repository would assert that a function
//! was called, which is not the thing that can be wrong. So these tests run against a
//! throwaway Postgres in Docker. `cargo test` fails with a clear message if Docker is
//! not running, rather than passing while testing nothing.
//!
//! **The container is shared; the pool is not.** Starting Postgres is the slow part, so
//! concurrent tests share one container. The connection pool, however, is built per
//! test. That is not a preference: `#[tokio::test]` gives every test its own runtime,
//! and a `PgPool` spawns background tasks on the runtime that created it. Share one pool
//! and the first test to finish takes its runtime — and the pool's connections — down
//! with it, leaving the rest to fail with pool timeouts that look exactly like
//! deadlocks. Per-test pools are small (two connections), so a whole binary stays well
//! inside Postgres's hundred-connection default.
//!
//! **The container is shared through a `Weak`, so it gets cleaned up.** Every live
//! [`TestApi`] holds an `Arc` of it and the static holds only a `Weak`, which means the
//! last test to finish drops the container and `testcontainers` removes it. Putting the
//! `Arc` in the static instead would be simpler and wrong: statics are never dropped, so
//! every `cargo test` run would leave a Postgres container behind for good. (Dropping
//! from inside a test is safe — `testcontainers` runs its async teardown on a dedicated
//! worker thread when the current runtime is single-threaded.) If tests happen not to
//! overlap, this degrades to a container per test, which is slower but equally correct.
//!
//! **One workspace per test.** Tests sharing a container share its database, so each
//! gets its own workspace — the service's own hard partition, which gives real isolation
//! for item and step tests. The exception is `list_workspaces`, which sees every
//! workspace in the container, so tests of it assert containment rather than an exact
//! set.

// Each test binary uses a different subset of these helpers, so the ones a given
// binary does not touch would otherwise be reported as dead code.
#![allow(dead_code)]
// See the note in each test root: clippy's in-tests allowances do not reach `tests/`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock, Weak};

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use slipway_api::config::ApiConfig;
use slipway_api::extract::WORKSPACE_HEADER;
use slipway_api::registration::build_api;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::ContainerAsync;
use tokio::sync::Mutex;
use tower::ServiceExt;

/// The Postgres port inside the container image.
const POSTGRES_PORT: u16 = 5432;

/// Connections each test's own pool may open. Two is enough for one request at a time
/// plus the migrator, and keeps a binary's worth of parallel tests far below Postgres's
/// hundred-connection default.
const POOL_SIZE: u32 = 2;

/// The container currently shared by the running tests, if any is still alive.
///
/// A `Weak`, so that when the last [`TestApi`] goes out of scope the container is
/// dropped and removed. The `Mutex` is held across the start, so fifteen tests beginning
/// at once produce one container rather than fifteen.
static CONTAINER: OnceLock<Mutex<Weak<SharedContainer>>> = OnceLock::new();

/// Hands out workspace ids that cannot collide within a container.
static NEXT_WORKSPACE: AtomicU32 = AtomicU32::new(1);

/// The running container, and the port it published.
struct SharedContainer {
    /// Held so the container outlives every test using it, and is removed once none is.
    /// Never called into after startup: its Docker client belongs to whichever test's
    /// runtime started it, and reaching into that from another runtime is exactly the
    /// mistake this harness is arranged to avoid.
    _container: ContainerAsync<Postgres>,
    /// The published port on the host.
    port: u16,
}

/// The shared container, starting one if none is currently alive.
async fn container() -> Arc<SharedContainer> {
    let slot = CONTAINER.get_or_init(|| Mutex::new(Weak::new()));
    let mut current = slot.lock().await;

    if let Some(running) = current.upgrade() {
        return running;
    }

    let container = Postgres::default()
        .start()
        .await
        .expect("Docker must be running: these tests use a throwaway Postgres");

    let port = container
        .get_host_port_ipv4(POSTGRES_PORT)
        .await
        .expect("the Postgres container should expose its port");

    let started = Arc::new(SharedContainer {
        _container: container,
        port,
    });

    *current = Arc::downgrade(&started);

    started
}

/// Which workspace a request should name.
#[derive(Debug, Clone, Copy)]
pub enum Scope<'a> {
    /// This test's own workspace, sent in the `X-Slipway-Workspace` header.
    Own,
    /// No workspace at all — for asserting the `400` that follows.
    Omitted,
    /// Some other workspace, named explicitly.
    Named(&'a str),
}

/// A response, with its body already parsed.
#[derive(Debug)]
pub struct TestResponse {
    /// The HTTP status.
    pub status: StatusCode,
    /// The parsed body, or `Value::Null` for a `204`.
    pub body: Value,
}

impl TestResponse {
    /// The `data` payload. Panics if the response was an error, naming it — a failed
    /// assertion is much easier to read than `Null` propagating into the next line.
    #[must_use]
    pub fn data(&self) -> &Value {
        assert!(
            self.body.get("data").is_some(),
            "expected a data envelope, got {} with body {}",
            self.status,
            self.body
        );

        &self.body["data"]
    }

    /// The `error.code` of a failure response.
    #[must_use]
    pub fn error_code(&self) -> &str {
        self.body["error"]["code"]
            .as_str()
            .unwrap_or_else(|| panic!("expected an error envelope, got body {}", self.body))
    }

    /// The `error.message` of a failure response.
    #[must_use]
    pub fn error_message(&self) -> &str {
        self.body["error"]["message"].as_str().unwrap_or_default()
    }

    /// Asserts the status and the error code together, since the two must agree.
    pub fn assert_error(&self, status: StatusCode, code: &str) {
        assert_eq!(
            self.status, status,
            "expected {status} but got {} with body {}",
            self.status, self.body
        );
        assert_eq!(self.error_code(), code, "body was {}", self.body);
    }
}

/// One test's view of the API: its own router and workspace, on a shared Postgres.
///
/// Field order is drop order, and it matters here: the router — and the connection pool
/// inside it — must go before the container it is connected to.
pub struct TestApi {
    router: Router,
    workspace: String,
    /// Keeps the shared container alive for as long as this test needs it, and lets the
    /// last test standing be the one that removes it.
    _container: Arc<SharedContainer>,
}

impl TestApi {
    /// Starts the shared container if needed, builds this test's own router, and creates
    /// a workspace for it.
    pub async fn start() -> Self {
        let container = container().await;
        let index = NEXT_WORKSPACE.fetch_add(1, Ordering::Relaxed);
        let workspace = format!("ws{index}");

        let config = ApiConfig {
            database_url: format!(
                "postgres://postgres:postgres@127.0.0.1:{}/postgres",
                container.port
            ),
            bind_address: "127.0.0.1:0".parse().expect("a valid test bind address"),
            max_connections: POOL_SIZE,
        };

        // The same entry point `main` uses, so what these tests drive is the real router
        // with the real middleware and the real migrations — not a second assembly of the
        // same parts that could disagree with it. Migrations are idempotent and take an
        // advisory lock, so every test running them is safe and all but the first is a
        // no-op.
        let router = build_api(&config)
            .await
            .expect("the API should start against the test container");

        let api = Self {
            router,
            workspace: workspace.clone(),
            _container: container,
        };

        let created = api
            .post_unscoped(
                "/v1/workspaces",
                json!({ "id": workspace, "name": format!("Workspace {index}") }),
            )
            .await;

        assert_eq!(
            created.status,
            StatusCode::CREATED,
            "the test workspace should have been created, got {}",
            created.body
        );

        api
    }

    /// This test's workspace id.
    #[must_use]
    pub fn workspace(&self) -> &str {
        &self.workspace
    }

    /// Sends a request, choosing how (or whether) to name the workspace.
    pub async fn request(
        &self,
        method: Method,
        uri: &str,
        scope: Scope<'_>,
        body: Option<Value>,
    ) -> TestResponse {
        let mut builder = Request::builder().method(method).uri(uri);

        match scope {
            Scope::Own => builder = builder.header(WORKSPACE_HEADER, &self.workspace),
            Scope::Named(other) => builder = builder.header(WORKSPACE_HEADER, other),
            Scope::Omitted => {}
        }

        let request = match body {
            Some(payload) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(payload.to_string())),
            None => builder.body(Body::empty()),
        }
        .expect("the test request should be well-formed");

        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("the router should always produce a response");

        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the response body should be readable");

        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or_else(|error| {
                panic!(
                    "expected JSON, got {error}: {}",
                    String::from_utf8_lossy(&bytes)
                )
            })
        };

        TestResponse { status, body }
    }

    /// `GET`, scoped to this test's workspace.
    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request(Method::GET, uri, Scope::Own, None).await
    }

    /// `POST` with a body, scoped to this test's workspace.
    pub async fn post(&self, uri: &str, body: Value) -> TestResponse {
        self.request(Method::POST, uri, Scope::Own, Some(body))
            .await
    }

    /// `POST` with no body, scoped to this test's workspace — the completion endpoints.
    pub async fn post_empty(&self, uri: &str) -> TestResponse {
        self.request(Method::POST, uri, Scope::Own, None).await
    }

    /// `PATCH` with a body, scoped to this test's workspace.
    pub async fn patch(&self, uri: &str, body: Value) -> TestResponse {
        self.request(Method::PATCH, uri, Scope::Own, Some(body))
            .await
    }

    /// `DELETE`, scoped to this test's workspace.
    pub async fn delete(&self, uri: &str) -> TestResponse {
        self.request(Method::DELETE, uri, Scope::Own, None).await
    }

    /// `GET` with no workspace header — for the workspace endpoints.
    pub async fn get_unscoped(&self, uri: &str) -> TestResponse {
        self.request(Method::GET, uri, Scope::Omitted, None).await
    }

    /// `POST` with no workspace header — for the workspace endpoints.
    pub async fn post_unscoped(&self, uri: &str, body: Value) -> TestResponse {
        self.request(Method::POST, uri, Scope::Omitted, Some(body))
            .await
    }

    /// `PATCH` with no workspace header — for the workspace endpoints.
    pub async fn patch_unscoped(&self, uri: &str, body: Value) -> TestResponse {
        self.request(Method::PATCH, uri, Scope::Omitted, Some(body))
            .await
    }

    /// `DELETE` with no workspace header — for the workspace endpoints.
    pub async fn delete_unscoped(&self, uri: &str) -> TestResponse {
        self.request(Method::DELETE, uri, Scope::Omitted, None)
            .await
    }

    /// Creates an item with the given title and step titles, and returns its `item`
    /// payload. Panics unless it was created, so a test's setup cannot fail silently.
    pub async fn create_item(&self, title: &str, step_titles: &[&str]) -> Value {
        let steps: Vec<Value> = step_titles
            .iter()
            .map(|step| json!({ "title": step }))
            .collect();

        let response = self
            .post(
                "/v1/items",
                json!({ "subject": "sub:test", "title": title, "steps": steps }),
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "item setup failed: {}",
            response.body
        );

        response.data()["item"].clone()
    }
}

/// The `id` of an item or step payload, as a string.
#[must_use]
pub fn id_of(value: &Value) -> String {
    value["id"]
        .as_str()
        .unwrap_or_else(|| panic!("expected an id in {value}"))
        .to_owned()
}

/// The ids of a `steps` array, in order.
#[must_use]
pub fn ids_of(values: &Value) -> Vec<String> {
    values
        .as_array()
        .unwrap_or_else(|| panic!("expected an array in {values}"))
        .iter()
        .map(id_of)
        .collect()
}

/// The `title`s of an array of items or steps, in order — the readable way to assert
/// an ordering.
#[must_use]
pub fn titles_of(values: &Value) -> Vec<String> {
    values
        .as_array()
        .unwrap_or_else(|| panic!("expected an array in {values}"))
        .iter()
        .map(|value| value["title"].as_str().unwrap_or_default().to_owned())
        .collect()
}
