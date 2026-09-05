//! Resolving a globally-addressed step back into its workspace.

use sqlx::PgConnection;

use crate::errors::ApiError;
use crate::models::item::Item;
use crate::models::step::Step;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::step;
use crate::services::support::item_lookup::require_item_for_update;

/// Resolves a step and its parent item, holding the item's row lock.
///
/// Steps are addressed globally — `PATCH /v1/steps/{id}` names no workspace and no
/// item — so this is the single point where a step id is checked against the
/// request's workspace. Every step operation goes through it. A mismatch is a
/// [`ApiError::StepNotFound`], never a 403 and never an item-level error: from the
/// caller's side, a step in another workspace does not exist.
///
/// Three statements, in this order, and the order is the point:
///
/// 1. read the step, unlocked, to learn which item it belongs to (a step never
///    changes parent, so this fact cannot go stale);
/// 2. lock the parent item — the gate every step write goes through;
/// 3. read the step again, now under that lock, so what the caller acts on is
///    what is actually in the row rather than what it was a moment before.
///
/// # Errors
///
/// [`ApiError::StepNotFound`] when the step does not exist, or its parent item is
/// not in this workspace, or it was deleted between the first and third read; or a
/// datastore failure.
pub async fn require_step(
    connection: &mut PgConnection,
    workspace: &WorkspaceId,
    id: StepId,
) -> Result<(Step, Item), ApiError> {
    let unlocked = step::read::find(&mut *connection, id)
        .await?
        .ok_or(ApiError::StepNotFound(id))?;

    let item = require_item_for_update(&mut *connection, workspace, unlocked.item_id)
        .await
        .map_err(|error| match error {
            // The item exists but not here, or not at all. Either way the answer
            // about *this step* is the same, and it must not name the item.
            ApiError::ItemNotFound(_) => ApiError::StepNotFound(id),
            other => other,
        })?;

    let step = step::read::find(&mut *connection, id)
        .await?
        .ok_or(ApiError::StepNotFound(id))?;

    Ok((step, item))
}

/// Resolves a step's parent item without locking it, for reads.
///
/// # Errors
///
/// [`ApiError::StepNotFound`] on a missing step or a workspace mismatch, or a
/// datastore failure.
pub async fn require_step_unlocked(
    connection: &mut PgConnection,
    workspace: &WorkspaceId,
    id: StepId,
) -> Result<(Step, Item), ApiError> {
    let step = step::read::find(&mut *connection, id)
        .await?
        .ok_or(ApiError::StepNotFound(id))?;

    let item = item::read::find(&mut *connection, workspace, step.item_id)
        .await?
        .ok_or(ApiError::StepNotFound(id))?;

    Ok((step, item))
}
