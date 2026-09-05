# slipway-api

A REST service over Postgres: a task list where every item can carry an ordered
walkthrough of steps.

> **Not the same process as the desktop app.** The rest of this repository is
> Slipway, a local-first Tauri app with a SQLite file and a learn-loop on every
> task. This crate is the server side: Postgres, and no learn-loop or quizzing in
> v0.1. It shares no code with `slipway-core` today, and the data models differ —
> but the desktop app is expected to surface this API in future, so treat the
> REST surface as a contract with a real client coming, not as an internal
> detail. That is the second reason the OpenAPI document is held to the standard
> it is; the MCP gateway is the first.

## The shape of it in one screen

Three entities, and one rule that runs through all of them.

| Entity        | What it is                                                       |
| ------------- | ---------------------------------------------------------------- |
| **Workspace** | A hard partition. Every item read and write is scoped to exactly one, and nothing crosses. Identified by a slug: `fieldstate`, `karo`. |
| **Item**      | One line on the "what's next" list. Belongs to a workspace and a `subject`; optionally carries a free-text `project` label. |
| **Step**      | One instruction in the walkthrough under an item. Ordered, markdown body, inherits its workspace and subject from the item. |

And the rule — the thing to internalise before changing any of this:

> **A `done` item never has a pending step.**

Every completion behaviour follows from it. It is stated once, in
[`services/support/status_rules.rs`](../src/services/support/status_rules.rs),
with the table of consequences.

## Running it

You need Postgres. Anything from 13 up; nothing here needs an extension.

```sh
docker run --rm -d --name slipway-pg \
  -e POSTGRES_PASSWORD=slipway -e POSTGRES_DB=slipway \
  -p 5432:5432 postgres:17
```

```sh
SLIPWAY_API_DATABASE_URL=postgres://postgres:slipway@localhost/slipway \
  cargo run -p slipway-api
```

Migrations run at startup — there is no separate migrate step. Then:

```sh
curl localhost:8080/v1/openapi.json | jq '.info.title'
```

### Configuration

| Variable                       | Default          | Notes                                        |
| ------------------------------ | ---------------- | -------------------------------------------- |
| `SLIPWAY_API_DATABASE_URL`     | —                | Required. Falls back to `DATABASE_URL`.      |
| `SLIPWAY_API_BIND`             | `127.0.0.1:8080` | Loopback by default: this service has no authentication, so an unconfigured run must not be reachable from a network. |
| `SLIPWAY_API_MAX_CONNECTIONS`  | `10`             | Pool ceiling, `1..=200`.                     |

Bad configuration fails at startup rather than on the first request.

### Logging

`tracing`, with per-crate levels from the crate path:

```sh
RUST_LOG=info,slipway_api=debug cargo run -p slipway-api
```

Note the **underscore**. The crate is `slipway-api`, the tracing target is
`slipway_api`. Getting that wrong is the usual reason a filter appears to do
nothing.

## Your first request

Every item and step request must name a workspace. Three ways, in precedence
order: a `workspace` field in the body, a `?workspace=` query parameter, or the
`X-Slipway-Workspace` header. Naming none is a `400`; naming one that does not
exist is also a `400`, not a `404` — on a scoped request the workspace is part
of *how the request is addressed*.

```sh
# Create the partition first.
curl -sX POST localhost:8080/v1/workspaces \
  -H 'content-type: application/json' \
  -d '{"id":"fieldstate","name":"Fieldstate"}'

# Create an item with its whole walkthrough in one atomic call.
curl -sX POST localhost:8080/v1/items \
  -H 'content-type: application/json' \
  -H 'X-Slipway-Workspace: fieldstate' \
  -d '{
        "subject": "sub:xyz",
        "project": "workspec",
        "title": "Publishing setup for 9 packages",
        "steps": [
          {"title": "Create the npm org", "body": "Run `npm org create`."},
          {"title": "Add the publish workflow"}
        ]
      }'

# Ask what to do next.
curl -s localhost:8080/v1/next -H 'X-Slipway-Workspace: fieldstate'
```

## Working on the code

```
src/
  models/       entities, value newtypes, request + response types
  repositories/ SQL, one module per table
  services/     one module per operation, each exposing `execute`
  handlers/     one file per operation: extract, delegate, convert
  extract/      workspace scoping, and rejections in this API's error shape
  routes.rs     every path this service serves
  openapi.rs    the generated document, and the tests that keep it honest
```

Read [CONTEXT.md](CONTEXT.md) for the type-by-type map, and
[decisions.md](decisions.md) for the places the v0.1 specification was silent or
self-contradictory and what was chosen instead.

### Four things that will surprise you

1. **Repository functions are generic over the executor, not boxed behind a
   trait.** That is load-bearing, not stylistic: a boxed repository holding a
   pool cannot join a caller's transaction, so `SELECT … FOR UPDATE` followed by
   a conditional `UPDATE` would run on two connections and race. Every rule here
   is a check-then-write of exactly that shape. The reasoning is in
   [`repositories.rs`](../src/repositories.rs).

2. **The parent item's row lock is the gate.** Anything that mutates a step, or
   reads step statuses to decide something, locks the item with `FOR UPDATE`
   first. Steps are never locked before their item. Bulk locks are taken in `id`
   order, which is stable across transactions, so concurrent reorders queue
   instead of deadlocking.

3. **All SQL is a literal string.** sqlx 0.9 rejects dynamically assembled SQL
   at compile time. The three tally queries in
   [`repositories/item/read.rs`](../src/repositories/item/read.rs) therefore
   repeat the same counting join rather than sharing it through a `format!` —
   change one and you must change all three.

4. **The column is `sort_order`; the JSON field is `order`.** `ORDER` is a
   reserved SQL word. The rename stops at the response models.

### The OpenAPI document is a deliverable

AI write access to Slipway comes from a generic gateway in front of this
service, with no hand-written adapter. Whatever the gateway can do is whatever
`/v1/openapi.json` says — so an operation with a vague description is an
operation that will be called wrongly.

The document is generated by `utoipa` from the `#[utoipa::path]` attributes on
the handlers and the rustdoc on the models, so it cannot drift from the code.
The tests in [`openapi.rs`](../src/openapi.rs) fail the build if a new operation
lacks an `operationId`, a summary, a description longer than its summary, a
documented failure response, or the workspace header. A further test in
[`tests/openapi_contract.rs`](../tests/openapi_contract.rs) drives every
documented path and method through the real router, so the document cannot
advertise an operation that is not there.

When you add an operation, write the `description` for a machine caller: say
**when to reach for it**, not just what it does, and name the surprises.
"Appending a pending step to a done item reopens the item" belongs in the
description, because a caller cannot discover it from the schema.

## Tests

```sh
cargo test -p slipway-api
```

Unit tests are inline, next to the code they test — the value newtypes, the
error mapping, the reorder planner, the OpenAPI assertions.

Integration tests run against a **real Postgres** in Docker, via
`testcontainers`. Docker must be running; without it the tests fail with a clear
message rather than passing while testing nothing. That choice is deliberate:
every rule in this service is enforced by SQL inside a transaction — cascades,
row locks, the completion rules — and a mocked repository would assert that a
function was called, which is not the thing that can be wrong.

Two harness details worth knowing before you add a test
([`tests/support/mod.rs`](../tests/support/mod.rs)):

- **The container is shared per test binary; the connection pool is not.**
  `#[tokio::test]` gives each test its own runtime, and a `PgPool` spawns
  background tasks on the runtime that created it. Share one pool and the first
  test to finish takes the pool's connections down with it — which shows up as
  pool timeouts that look exactly like deadlocks.
- **Each test gets its own workspace.** Tests share one database and rely on the
  service's own partition for isolation. `list_workspaces` is the exception: it
  sees every workspace in the binary, so assert containment, not equality.

## Not in v0.1

No authentication, no authorization, no MCP surface, no attachments, due dates,
recurrence, notifications, or offline sync. The `subject` on an item records
which identity it belongs to and is filterable, but it is supplied by the caller
and never verified — a label, not a permission. Do not build anything on it that
assumes otherwise.
