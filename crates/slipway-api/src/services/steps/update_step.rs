//! Updates a step's fields, honouring the completion rules in both directions.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_summary::ItemSummary;
use crate::models::requests::update_step::UpdateStepRequest;
use crate::models::status::Status;
use crate::models::step::Step;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::step;
use crate::repositories::step::step_patch::StepPatch;
use crate::services::support::item_lookup::require_summary;
use crate::services::support::status_rules::{
    complete_item_if_last_step_done, reopen_item_if_step_pending,
};
use crate::services::support::step_lookup::require_step;
use crate::services::support::workspace_guard::ensure_workspace;

/// What an update produced.
#[derive(Debug)]
pub struct UpdatedStep {
    /// The step afterwards.
    pub step: Step,
    /// The parent item afterwards, which the status rules may have moved.
    pub item: ItemSummary,
}

/// Applies a partial update, then repairs the item's status if the step's status
/// moved.
///
/// The rules are gated on an actual **transition**, not on what the request asked
/// for. A patch that sets an already-`done` step to `done` changes nothing, so it
/// must not
/// complete the parent item — otherwise a no-op write on a reopened item whose steps
/// are all finished would quietly close it again, and the caller would have no idea
/// which of its calls did that.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::StepNotFound`] — which also covers a
/// step whose item is in another workspace — or a datastore failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    id: StepId,
    patch_request: &UpdateStepRequest,
) -> Result<UpdatedStep, ApiError> {
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    let (current, item) = require_step(&mut transaction, workspace, id).await?;

    let patch = StepPatch {
        title: patch_request.title.as_ref(),
        body: patch_request.body.as_ref().map(Option::as_ref),
        status: patch_request.status,
        sort_order: patch_request.order,
    };

    let updated = if patch.is_empty() {
        current.clone()
    } else {
        step::write::update(&mut *transaction, id, patch)
            .await?
            .ok_or(ApiError::StepNotFound(id))?
    };

    let was_pending = current.status.is_pending();
    match updated.status {
        Status::Done if was_pending => {
            complete_item_if_last_step_done(&mut transaction, &item).await?;
        }
        Status::Pending if !was_pending => {
            reopen_item_if_step_pending(&mut transaction, &item).await?;
        }
        _ => {}
    }

    let item = require_summary(&mut *transaction, workspace, item.id).await?;

    transaction.commit().await?;

    Ok(UpdatedStep {
        step: updated,
        item,
    })
}
