//! The workspace scoping check.

use sqlx::{Executor, Postgres};

use crate::errors::ApiError;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::workspace_repository;

/// Fails unless the workspace exists.
///
/// Every scoped operation calls this before touching an item or a step. Without
/// it, a request naming a workspace that does not exist would come back as an
/// empty list or a 404 on the item — both of which read as "your data is gone"
/// rather than "you asked in the wrong place".
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`] — a `400`, because on a scoped request the
/// workspace is part of how the request is addressed — or a datastore failure.
pub async fn ensure_workspace<'e, E>(executor: E, workspace: &WorkspaceId) -> Result<(), ApiError>
where
    E: Executor<'e, Database = Postgres>,
{
    if workspace_repository::exists(executor, workspace).await? {
        Ok(())
    } else {
        Err(ApiError::UnknownWorkspace(workspace.clone()))
    }
}

/// Fails unless the workspace exists, and holds its row for the rest of the
/// transaction.
///
/// The variant used by operations that read `max(sort_order)` or renumber a whole
/// list. It does the same check as [`ensure_workspace`] and takes the lock in the
/// same statement, so there is no window between the two.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`] or a datastore failure.
pub async fn lock_workspace<'e, E>(executor: E, workspace: &WorkspaceId) -> Result<(), ApiError>
where
    E: Executor<'e, Database = Postgres>,
{
    if workspace_repository::lock(executor, workspace).await? {
        Ok(())
    } else {
        Err(ApiError::UnknownWorkspace(workspace.clone()))
    }
}
