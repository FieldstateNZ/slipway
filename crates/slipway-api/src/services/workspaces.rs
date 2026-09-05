//! The workspace operations.
//!
//! The only operations that are not workspace-scoped: here the workspace is the
//! resource, so a missing one is a `404` rather than the `400` a scoped request
//! gets. See [`ApiError`](crate::errors::ApiError) for why those differ.

pub mod create_workspace;
pub mod delete_workspace;
pub mod list_workspaces;
pub mod update_workspace;
