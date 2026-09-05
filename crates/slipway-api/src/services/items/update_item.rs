//! Updates an item's fields, honouring the completion rules.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_detail::ItemDetail;
use crate::models::item_id::ItemId;
use crate::models::requests::update_item::UpdateItemRequest;
use crate::models::status::Status;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::item::item_patch::ItemPatch;
use crate::repositories::step;
use crate::services::support::item_detail::with_steps;
use crate::services::support::item_lookup::require_item_for_update;
use crate::services::support::workspace_guard::ensure_workspace;

/// Applies a partial update, then applies whatever the new status implies.
///
/// Setting `status` here is not merely a column write, and that is why this goes
/// through a transaction: `done` has to complete the item's pending steps, exactly
/// as `POST /v1/items/{id}/complete` does. Two ways to say the same thing must mean
/// the same thing, or a caller will discover the difference by leaving an item
/// `done` with three steps still outstanding.
///
/// `pending` is the asymmetric case: reopening an item leaves its steps alone. The
/// steps record what was actually done, and reopening the item does not undo any of
/// it.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::ItemNotFound`], or a datastore
/// failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    id: ItemId,
    request: UpdateItemRequest,
) -> Result<ItemDetail, ApiError> {
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    let current = require_item_for_update(&mut *transaction, workspace, id).await?;

    let patch = ItemPatch {
        title: request.title.as_ref(),
        subject: request.subject.as_ref(),
        project: request.project.as_ref().map(Option::as_ref),
        status: request.status,
        sort_order: request.order,
    };

    // An empty PATCH reads the item back untouched rather than stamping
    // `updated_at` to record that nothing was asked for.
    let updated = if patch.is_empty() {
        current
    } else {
        item::write::update(&mut *transaction, workspace, id, patch)
            .await?
            .ok_or(ApiError::ItemNotFound(id))?
    };

    if request.status == Some(Status::Done) {
        step::write::complete_all_pending(&mut *transaction, id).await?;
    }

    let detail = with_steps(&mut *transaction, updated).await?;

    transaction.commit().await?;

    Ok(detail)
}
