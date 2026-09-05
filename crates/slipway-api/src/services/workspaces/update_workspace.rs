//! Renames a workspace.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::requests::update_workspace::UpdateWorkspaceRequest;
use crate::models::workspace::Workspace;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::workspace_repository;

/// Renames a workspace.
///
/// # Errors
///
/// [`ApiError::WorkspaceNotFound`] when no such workspace exists — a `404`, because
/// here the workspace is the resource being addressed rather than the scope a
/// request is made in — or a datastore failure.
pub async fn execute(
    pool: &PgPool,
    id: &WorkspaceId,
    request: UpdateWorkspaceRequest,
) -> Result<Workspace, ApiError> {
    workspace_repository::rename(pool, id, &request.name)
        .await?
        .ok_or_else(|| ApiError::WorkspaceNotFound(id.clone()))
}
