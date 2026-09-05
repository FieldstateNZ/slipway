//! Lists every workspace.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::workspace::Workspace;
use crate::repositories::workspace_repository;

/// Reads every workspace, ordered by id.
///
/// Unfiltered and unpaginated: workspaces are hard partitions a team creates by
/// hand, so there are a handful of them, not thousands.
///
/// # Errors
///
/// A datastore failure.
pub async fn execute(pool: &PgPool) -> Result<Vec<Workspace>, ApiError> {
    Ok(workspace_repository::list(pool).await?)
}
