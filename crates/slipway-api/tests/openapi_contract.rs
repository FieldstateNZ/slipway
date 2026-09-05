//! The document a gateway reads, checked against the service that serves it.
//!
//! The unit tests in `openapi.rs` assert the document is *complete* — operation ids,
//! descriptions, the workspace header, the error codes. What they cannot check is that
//! it is *true*: that every operation it advertises is actually routed. That is what
//! this file does, by driving the real router with every path and method the document
//! publishes.

// Test code asserts against known-good values, so a panic on an unexpected shape *is*
// the failure being reported. The workspace lints deny these in library code, and
// clippy's `allow-unwrap-in-tests` family only reaches `#[cfg(test)]` modules — not
// files under `tests/`, which it treats as ordinary code.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use slipway_api::openapi::ApiDoc;
use support::{Scope, TestApi};
use utoipa::OpenApi;

/// A uuid that exists nowhere. Also a valid workspace slug — lowercase hex and hyphens,
/// starting with a digit — so one substitution serves every `{id}` in the document.
const ABSENT_ID: &str = "3b7d5f21-8e44-4c19-b2a6-0f5c8d3e7a92";

/// The method keys utoipa can emit inside a path item.
const METHODS: [&str; 7] = ["get", "put", "post", "delete", "options", "head", "patch"];

#[tokio::test]
async fn the_endpoint_serves_the_generated_document_unwrapped() {
    let api = TestApi::start().await;

    let served = api.get_unscoped("/v1/openapi.json").await;

    assert_eq!(served.status, StatusCode::OK);

    // Not enveloped: a gateway feeds this body straight to an OpenAPI parser, and
    // `{ "data": … }` would make it something that merely contains a document.
    assert!(
        served.body.get("data").is_none(),
        "the document must not be wrapped in the data envelope"
    );
    assert!(served.body["openapi"].as_str().unwrap().starts_with("3.1"));

    // And it is the document generated from this build, not a copy that could lag it.
    let generated = serde_json::to_value(ApiDoc::openapi()).unwrap();
    assert_eq!(served.body, generated);
}

#[tokio::test]
async fn every_documented_operation_is_actually_routed() {
    let api = TestApi::start().await;

    let document = serde_json::to_value(ApiDoc::openapi()).unwrap();
    let paths = document["paths"].as_object().unwrap().clone();

    let mut checked = 0_usize;

    for (template, item) in paths {
        for (method, _operation) in item.as_object().unwrap() {
            if !METHODS.contains(&method.as_str()) {
                continue;
            }

            let uri = template.replace("{id}", ABSENT_ID);
            let verb = Method::from_bytes(method.to_uppercase().as_bytes())
                .expect("the document should only name real HTTP methods");

            // A body only has to be well-formed JSON: reaching a handler at all is the
            // thing being tested, so a validation failure is a pass.
            let body = match verb {
                Method::POST | Method::PATCH | Method::PUT => Some(json!({})),
                _ => None,
            };

            let response = api.request(verb.clone(), &uri, Scope::Own, body).await;

            assert!(
                !is_router_miss(response.status, &response.body),
                "{verb} {uri} is documented but not routed: the router returned {} with \
                 an empty body",
                response.status
            );

            checked += 1;
        }
    }

    // A guard against the loop silently finding nothing to do.
    assert!(
        checked >= 18,
        "expected at least 18 documented operations, checked {checked}"
    );
}

/// Whether a response came from the router rather than from a handler.
///
/// axum answers an unmatched path with a bodiless `404` and a matched path with the
/// wrong method with a bodiless `405`. Every handler-produced failure in this service
/// carries an error envelope, so an empty body with either status means the request
/// never reached one.
fn is_router_miss(status: StatusCode, body: &Value) -> bool {
    body.is_null()
        && matches!(
            status,
            StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED
        )
}

#[tokio::test]
async fn the_static_reorder_path_is_not_mistaken_for_an_item_id() {
    let api = TestApi::start().await;
    let item = api.create_item("Only item", &[]).await;
    let item_id = item["id"].as_str().unwrap().to_owned();

    // `/v1/items/reorder` and `/v1/items/{id}` overlap. axum matches the static segment
    // first, but that is a property of the router worth pinning: if it ever changed,
    // reorder requests would start being parsed as an item id and fail as malformed uuids.
    let reordered = api
        .post("/v1/items/reorder", json!({ "item_ids": [item_id] }))
        .await;

    assert_eq!(reordered.status, StatusCode::OK);
    assert_eq!(reordered.data()["items"].as_array().unwrap().len(), 1);
}
