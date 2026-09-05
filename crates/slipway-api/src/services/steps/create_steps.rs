//! Appends steps to an existing walkthrough.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_id::ItemId;
use crate::models::item_summary::ItemSummary;
use crate::models::requests::create_steps::CreateStepsRequest;
use crate::models::sort_order::SortOrder;
use crate::models::step::Step;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::step;
use crate::repositories::step::new_step_row::NewStepRow;
use crate::services::support::item_lookup::{require_item_for_update, require_summary};
use crate::services::support::status_rules::reopen_item_if_step_pending;
use crate::services::support::workspace_guard::ensure_workspace;

/// What an append produced.
#[derive(Debug)]
pub struct AppendedSteps {
    /// The new steps, in the order they were supplied.
    pub steps: Vec<Step>,
    /// The parent item afterwards — which may have reopened.
    pub item: ItemSummary,
}

/// Appends steps after every existing step of the item.
///
/// Two things happen here that a caller should know about:
///
/// * The parent item's row is locked for the transaction, which is what makes
///   `max(sort_order) + 1` a safe position to append at.
/// * **Appending a pending step to a `done` item reopens the item.** A finished item
///   with an outstanding step would contradict itself, and of the two ways to
///   resolve that — reject the write, or accept that the item is not finished after
///   all — the second is what the caller was actually saying. The returned item
///   shows the new status.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::ItemNotFound`], or a datastore
/// failure. Nothing is written unless everything is.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    item_id: ItemId,
    request: &CreateStepsRequest,
) -> Result<AppendedSteps, ApiError> {
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    let item = require_item_for_update(&mut *transaction, workspace, item_id).await?;

    let highest = step::order::max_sort_order(&mut *transaction, item.id).await?;
    let positions = SortOrder::sequence_after(highest, request.steps.len())?;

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

    let steps = step::write::insert_many(&mut *transaction, item.id, &rows).await?;

    reopen_item_if_step_pending(&mut transaction, &item).await?;

    let item = require_summary(&mut *transaction, workspace, item.id).await?;

    transaction.commit().await?;

    Ok(AppendedSteps { steps, item })
}
