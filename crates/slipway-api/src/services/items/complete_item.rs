//! Completes an item and its whole walkthrough.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_detail::ItemDetail;
use crate::models::item_id::ItemId;
use crate::models::status::Status;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::step;
use crate::services::support::item_detail::with_steps;
use crate::services::support::item_lookup::require_item_for_update;
use crate::services::support::workspace_guard::ensure_workspace;

/// Marks the item `done` and every pending step under it `done`, in one
/// transaction.
///
/// Idempotent: completing an already-finished item succeeds and returns it
/// unchanged rather than raising a conflict. A gateway retrying a call it is unsure
/// landed should not have to distinguish "already done" from "failed", and there is
/// no state here that a second completion could corrupt.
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
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    let current = require_item_for_update(&mut *transaction, workspace, id).await?;

    step::write::complete_all_pending(&mut *transaction, id).await?;

    let completed = if current.status.is_pending() {
        item::write::set_status(&mut *transaction, id, Status::Done).await?
    } else {
        current
    };

    let detail = with_steps(&mut *transaction, completed).await?;

    transaction.commit().await?;

    Ok(detail)
}
