//! Reads one item with its walkthrough.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_detail::ItemDetail;
use crate::models::item_id::ItemId;
use crate::models::workspace_id::WorkspaceId;
use crate::services::support::item_detail::with_steps;
use crate::services::support::item_lookup::require_item;
use crate::services::support::workspace_guard::ensure_workspace;

/// Reads an item and every step under it, whatever their status.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::ItemNotFound`], or a datastore
/// failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<ItemDetail, ApiError> {
    ensure_workspace(pool, workspace).await?;

    let item = require_item(pool, workspace, id).await?;

    with_steps(pool, item).await
}
