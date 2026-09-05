//! Rewrites the order of one item's steps.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_id::ItemId;
use crate::models::requests::reorder_steps::ReorderStepsRequest;
use crate::models::sort_order::SortOrder;
use crate::models::step::Step;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::step;
use crate::services::support::item_lookup::require_item_for_update;
use crate::services::support::reorder_plan::{plan_reorder, UnknownId};
use crate::services::support::workspace_guard::ensure_workspace;

/// Renumbers the item's steps so the supplied ids lead, in the order given.
///
/// Identical semantics to the item reorder — same planning function, same rule for
/// omitted ids — scoped to the item in the path rather than the workspace.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::ItemNotFound`];
/// [`ApiError::BadRequest`] when an id does not belong to this item, which fails the
/// whole reorder; or a datastore failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    item_id: ItemId,
    request: &ReorderStepsRequest,
) -> Result<Vec<Step>, ApiError> {
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    let item = require_item_for_update(&mut *transaction, workspace, item_id).await?;

    let existing = step::order::lock_ordering(&mut *transaction, item.id).await?;

    let sequence = plan_reorder(existing, &request.step_ids).map_err(|UnknownId(id)| {
        ApiError::BadRequest(format!("step {id} does not belong to item {item_id}"))
    })?;

    let positions = SortOrder::sequence_after(None, sequence.len())?;
    let plan: Vec<(StepId, SortOrder)> = sequence.into_iter().zip(positions).collect();

    step::order::apply_orders(&mut *transaction, &plan).await?;

    let reordered = step::read::list_for_item(&mut *transaction, item.id).await?;

    transaction.commit().await?;

    Ok(reordered)
}
