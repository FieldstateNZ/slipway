//! Deletes a workspace and everything in it.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::workspace_repository;

/// Deletes a workspace, cascading to every item in it and, through those, to every
/// step.
///
/// Hard delete. There is no archive and no soft-delete flag, so this is not
/// recoverable through the API — the cascade is declared on the foreign keys, which
/// means the database performs it in one statement and cannot leave half of it done.
///
/// # Errors
///
/// [`ApiError::WorkspaceNotFound`] when no such workspace exists, or a datastore
/// failure.
pub async fn execute(pool: &PgPool, id: &WorkspaceId) -> Result<(), ApiError> {
    if workspace_repository::delete(pool, id).await? {
        Ok(())
    } else {
        Err(ApiError::WorkspaceNotFound(id.clone()))
    }
}
