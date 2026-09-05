//! Creates a workspace.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::requests::create_workspace::CreateWorkspaceRequest;
use crate::models::workspace::Workspace;
use crate::repositories::workspace_repository;

/// Inserts a workspace, or reports the id as taken.
///
/// The duplicate is caught from the unique violation rather than by checking first.
/// A check-then-insert would have to hold a lock to be correct — two concurrent
/// creates of the same id would both see it free — and the index already enforces
/// exactly this, atomically. Letting it, and translating its complaint, is both
/// shorter and right.
///
/// # Errors
///
/// [`ApiError::WorkspaceExists`] when the id is taken, or a datastore failure.
pub async fn execute(
    pool: &PgPool,
    request: CreateWorkspaceRequest,
) -> Result<Workspace, ApiError> {
    match workspace_repository::insert(pool, &request.id, &request.name).await {
        Ok(workspace) => Ok(workspace),
        Err(sqlx::Error::Database(failure)) if failure.is_unique_violation() => {
            Err(ApiError::WorkspaceExists(request.id))
        }
        Err(other) => Err(other.into()),
    }
}
