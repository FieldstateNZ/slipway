//! One handler per operation. Each extracts, resolves the workspace, delegates, and
//! converts.
//!
//! No business logic lives here — a handler that reads longer than a dozen lines is a
//! sign a rule leaked out of [`crate::services`]. Errors are not handled either:
//! [`ApiError`](crate::errors::ApiError) renders itself, so the `?` operator is the
//! whole error path and a handler cannot assemble the wrong status code.
//!
//! The `#[utoipa::path]` attribute on each is the source of that operation's entry in
//! `/v1/openapi.json`. It is deliberately attached to the handler rather than kept in
//! a separate document: a gateway is the primary consumer of this API, so an
//! operation's description is part of its implementation, and putting them in the same
//! file is what keeps them true to each other.

pub mod complete_item;
pub mod complete_step;
pub mod create_item;
pub mod create_steps;
pub mod create_workspace;
pub mod delete_item;
pub mod delete_step;
pub mod delete_workspace;
pub mod get_item;
pub mod get_next;
pub mod get_openapi;
pub mod list_items;
pub mod list_workspaces;
pub mod reorder_items;
pub mod reorder_steps;
pub mod update_item;
pub mod update_step;
pub mod update_workspace;
