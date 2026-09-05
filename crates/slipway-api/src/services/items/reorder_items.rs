//! Rewrites the order of a workspace's items.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_id::ItemId;
use crate::models::item_summary::ItemSummary;
use crate::models::requests::reorder_items::ReorderItemsRequest;
use crate::models::sort_order::SortOrder;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::item::item_filter::ItemFilter;
use crate::services::support::reorder_plan::{plan_reorder, UnknownId};
use crate::services::support::workspace_guard::lock_workspace;

/// Renumbers the workspace's items so the supplied ids lead, in the order given.
///
/// The whole workspace is renumbered, not just the named ids, because the rule
/// "omitted items sort after the supplied set" cannot be honoured by touching only
/// the named rows — the omitted ones have to move too. They keep their relative
/// order among themselves; see
/// [`crate::services::support::reorder_plan::plan_reorder`].
///
/// Returns every item in the workspace in its new order, in whatever status, since
/// a reorder concerns all of them.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`]; [`ApiError::BadRequest`] when an id is not in
/// this workspace, which fails the whole reorder rather than applying part of it;
/// or a datastore failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    request: &ReorderItemsRequest,
) -> Result<Vec<ItemSummary>, ApiError> {
    let mut transaction = pool.begin().await?;

    lock_workspace(&mut *transaction, workspace).await?;

    let existing = item::order::lock_ordering(&mut *transaction, workspace).await?;

    let sequence = plan_reorder(existing, &request.item_ids).map_err(|UnknownId(id)| {
        ApiError::BadRequest(format!("item {id} is not in workspace {workspace}"))
    })?;

    let positions = SortOrder::sequence_after(None, sequence.len())?;
    let plan: Vec<(ItemId, SortOrder)> = sequence.into_iter().zip(positions).collect();

    item::order::apply_orders(&mut *transaction, &plan).await?;

    let reordered = item::read::list(&mut *transaction, workspace, ItemFilter::default()).await?;

    transaction.commit().await?;

    Ok(reordered)
}
