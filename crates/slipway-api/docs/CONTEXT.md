# slipway-api — context

Domain map for working on this crate without reading every file.

## Boundary

A REST service, integrated over HTTP only. It shares no code with `slipway-core`
(the Tauri desktop app's SQLite engine) and the data models differ — different
database, no learn-loop.

Two clients are expected: a generic MCP gateway that reads `/v1/openapi.json`
(the crate itself is oblivious to MCP), and the desktop app, which is expected to
surface this API in future. Both consume the published surface, so changing a
response shape is a breaking change, not a refactor.

- Inbound: HTTP, base path `/v1`.
- Outbound: Postgres, via `sqlx` 0.9. Nothing else — no network calls, no
  filesystem, no clock injection.
- The schema is owned outright: migrations are embedded and run at startup.

## The invariant

> A `done` item never has a pending step.

One-directional. An item whose steps are all done may still be `pending` (a
reopened item, or one whose last pending step was deleted). Enforced by
`services/support/status_rules.rs`, which holds the table of consequences.

## Layers

| Layer          | Location        | Role                                                                 |
| -------------- | --------------- | -------------------------------------------------------------------- |
| Handlers       | `handlers/`     | One file per operation. Extract, resolve the workspace, delegate, convert. No logic, no status codes. |
| Services       | `services/`     | One module per operation, each a free `execute` taking `&PgPool`. Owns transactions and the rules. |
| Repositories   | `repositories/` | Executor-generic SQL functions, one module per table. No workspace checks — see below. |
| Models         | `models/`       | Entities, value newtypes, request and response types.                |
| Extractors     | `extract/`      | Workspace scoping; rejections re-dressed in this API's error envelope. |

Services are free functions rather than structs because there is nothing to
inject beyond the pool and nothing worth substituting: the thing that can be
wrong here is the SQL, which is tested against a real Postgres.

## Key types

### Value newtypes (`models/`)

Each has a private field and a checked `parse`, so holding one proves the value
was validated. This is why no layer re-checks input defensively.

| Type            | Rule                                                             |
| --------------- | ---------------------------------------------------------------- |
| `WorkspaceId`   | Slug: 1–64 chars of `[a-z0-9_-]`, starting alphanumeric.          |
| `WorkspaceName` | Non-blank, ≤ 200 chars.                                          |
| `Title`         | Non-blank, ≤ 500 chars. Shared by items and steps.                |
| `Subject`       | Non-blank, ≤ 200 chars. Format otherwise unconstrained.           |
| `Project`       | Non-blank, ≤ 200 chars. Nullable at the item level.               |
| `StepBody`      | Non-blank markdown, ≤ 50 000 chars. Nullable.                     |
| `SortOrder`     | Finite `f64`. Rejects `NaN` and infinities.                       |
| `ItemId`, `StepId` | uuid v4, minted by the service. Distinct types on purpose.     |
| `Status`        | `Pending` \| `Done`. Backed by the Postgres enum `slipway_status`. |
| `StatusFilter`  | `Pending` \| `Done` \| `All`, **defaulting to `Pending`**.         |

`ValueError` is the single validation failure type; it becomes a `400` with its
message passed through verbatim.

### Entities

`Workspace`, `Item`, `Step` are database rows (`sqlx::FromRow`).
`ItemSummary` is an item plus its step tallies from SQL; `ItemDetail` is an item
plus its steps.

### Errors

`ApiError` (in `errors.rs`) is the one error type, and renders itself through
`IntoResponse`. Two variants are easy to confuse:

- `UnknownWorkspace` → **400**. A scoped request named a workspace that does not
  exist; the workspace is part of the addressing, like a missing header.
- `WorkspaceNotFound` → **404**. A workspace *endpoint* addressed a missing
  workspace, where the workspace is the resource.

`ErrorCode` is the published enum: `bad_request`, `not_found`, `conflict`,
`internal`. HTTP status always mirrors it. A 500 logs its cause and returns a
fixed message — database errors can carry table names and row values.

## Concurrency contract

Read this before touching a service.

1. **The parent item's row lock is the gate.** Any operation that mutates a step,
   or reads step statuses to decide something, calls
   `require_item_for_update` first and does everything else inside that lock.
   Steps are never locked before their item.
2. **Ordering operations lock the scope.** Appending an item or reordering the
   workspace locks the *workspace* row (`workspace_repository::lock`); appending
   or reordering steps locks the *item* row. Both read a maximum or renumber a
   list, and both are wrong under a concurrent write.
3. **Bulk locks are taken in `id` order** (`lock_ordering`), which is identical
   across transactions, so two concurrent reorders of one scope queue rather than
   deadlock. Sequencing is applied afterwards, in Rust.
4. **Repositories take the executor as a parameter** so a service can pass
   `&mut *tx` and have several statements share one connection. This is what
   makes the check-then-write rules correct.

## Workspace partition

Steps are addressed globally (`/v1/steps/{id}`) but carry no workspace column —
they reach it through `item_id`. `services/support/step_lookup::require_step` is
the **single** place a step id is checked against the request's workspace, and
every step operation goes through it. A mismatch is a `StepNotFound`, never a
403 and never an item-level error: from the caller's side, a step in another
workspace does not exist.

## Where the interesting logic lives

| Question                                   | File                                            |
| ------------------------------------------ | ----------------------------------------------- |
| What do the completion rules do, and why?  | `services/support/status_rules.rs`              |
| How does a partial reorder sequence?       | `services/support/reorder_plan.rs` (pure, unit-tested) |
| How is the workspace chosen from a request?| `extract/workspace_scope.rs`                    |
| Why are repositories not boxed traits?     | `repositories.rs` (module docs)                 |
| What does the gateway see?                 | `openapi.rs`                                    |
| Which spec ambiguities were resolved how?  | `docs/decisions.md`                             |

## Operations

18 total. `operationId`s are `verb_noun` and stable:

`get_openapi` · `list_workspaces` `create_workspace` `update_workspace`
`delete_workspace` · `list_items` `get_item` `create_item` `update_item`
`delete_item` `complete_item` `reorder_items` · `create_steps` `update_step`
`delete_step` `complete_step` `reorder_steps` · `get_next`

Successful bodies are wrapped `{ "data": … }`; failures
`{ "error": { "code", "message" } }`. `/v1/openapi.json` is the one unwrapped
response, and `204`s carry no body.
