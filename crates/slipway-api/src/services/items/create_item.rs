//! Creates an item, with its walkthrough if one was supplied.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_detail::ItemDetail;
use crate::models::item_id::ItemId;
use crate::models::requests::create_item::CreateItemRequest;
use crate::models::sort_order::SortOrder;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::item::new_item::NewItem;
use crate::repositories::step;
use crate::repositories::step::new_step_row::NewStepRow;
use crate::services::support::workspace_guard::lock_workspace;

/// Creates an item and every step supplied with it, in one transaction.
///
/// Atomic by requirement, not by preference: a caller that sends nine steps and
/// receives an item with four has no way to tell which four, and no safe way to
/// retry. Either the whole walkthrough exists or none of it does.
///
/// The workspace row is locked for the duration because the item's position is
/// `max(sort_order) + 1` — a read followed by a write, which without the lock lets
/// two concurrent creates claim the same position.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], a [`ValueError`](crate::models::ValueError) if
/// the step positions cannot be numbered, or a datastore failure. Nothing is
/// written unless everything is.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    request: CreateItemRequest,
) -> Result<ItemDetail, ApiError> {
    let mut transaction = pool.begin().await?;

    lock_workspace(&mut *transaction, workspace).await?;

    let highest = item::order::max_sort_order(&mut *transaction, workspace).await?;
    let position = SortOrder::append(highest, 1)?;

    let item = item::write::insert(
        &mut *transaction,
        NewItem {
            id: ItemId::new(),
            workspace_id: workspace,
            subject: &request.subject,
            project: request.project.as_ref(),
            title: &request.title,
            sort_order: position,
        },
    )
    .await?;

    // Inline steps are numbered by array position: the caller wrote them in the
    // order they should be done, and that is the whole instruction.
    let positions = SortOrder::sequence_after(None, request.steps.len())?;
    let rows: Vec<NewStepRow<'_>> = request
        .steps
        .iter()
        .zip(positions)
        .map(|(new_step, sort_order)| NewStepRow {
            id: StepId::new(),
            title: &new_step.title,
            body: new_step.body.as_ref(),
            sort_order,
        })
        .collect();

    let steps = if rows.is_empty() {
        Vec::new()
    } else {
        step::write::insert_many(&mut *transaction, item.id, &rows).await?
    };

    transaction.commit().await?;

    Ok(ItemDetail { item, steps })
}
