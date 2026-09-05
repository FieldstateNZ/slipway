//! Deletes an item and its steps.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_id::ItemId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::services::support::workspace_guard::ensure_workspace;

/// Deletes an item, cascading to its steps.
///
/// Hard delete, and the cascade is declared on the step foreign key — so the two
/// happen in one statement and cannot half-succeed. Nothing is archived and nothing
/// is recoverable through this API.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::ItemNotFound`] when the item is not
/// in this workspace, or a datastore failure.
pub async fn execute(pool: &PgPool, workspace: &WorkspaceId, id: ItemId) -> Result<(), ApiError> {
    ensure_workspace(pool, workspace).await?;

    if item::write::delete(pool, workspace, id).await? {
        Ok(())
    } else {
        Err(ApiError::ItemNotFound(id))
    }
}
