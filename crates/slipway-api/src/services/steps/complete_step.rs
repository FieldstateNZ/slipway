//! Completes one step, and the item if that was the last of them.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_summary::ItemSummary;
use crate::models::status::Status;
use crate::models::step::Step;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::step;
use crate::services::support::item_lookup::require_summary;
use crate::services::support::status_rules::complete_item_if_last_step_done;
use crate::services::support::step_lookup::require_step;
use crate::services::support::workspace_guard::ensure_workspace;

/// What a completion produced.
#[derive(Debug)]
pub struct CompletedStep {
    /// The step that was completed.
    pub step: Step,
    /// The next pending step of the same item, if any is left.
    pub next_step: Option<Step>,
    /// The parent item afterwards.
    pub item: ItemSummary,
}

/// Marks the step `done`, completes the item if no pending step remains, and
/// reports what to do next.
///
/// The whole point of the endpoint is the third field: a caller working through a
/// walkthrough completes a step and is handed the next one, without a second round
/// trip and without having to re-derive "which is next" from an ordered list.
///
/// `next_step` is `None` exactly when nothing pending is left — which is also when
/// `item.status` has become `done`. The two facts are read inside the same
/// transaction as the write, so they cannot disagree.
///
/// Idempotent: completing an already-done step returns the current state and leaves
/// the item alone. It does not complete the item, because nothing transitioned.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::StepNotFound`], or a datastore
/// failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    id: StepId,
) -> Result<CompletedStep, ApiError> {
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    let (current, item) = require_step(&mut transaction, workspace, id).await?;

    let step = if current.status.is_pending() {
        let completed = step::write::set_status(&mut *transaction, id, Status::Done).await?;
        complete_item_if_last_step_done(&mut transaction, &item).await?;
        completed
    } else {
        current
    };

    let next_step = step::read::first_pending(&mut *transaction, item.id).await?;
    let item = require_summary(&mut *transaction, workspace, item.id).await?;

    transaction.commit().await?;

    Ok(CompletedStep {
        step,
        next_step,
        item,
    })
}
