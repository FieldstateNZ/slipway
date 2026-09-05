//! Deletes a step.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::step;
use crate::services::support::step_lookup::require_step;
use crate::services::support::workspace_guard::ensure_workspace;

/// Deletes a step, leaving the parent item's status alone.
///
/// Deliberately no completion rule here, even when the deleted step was the item's
/// last pending one. Removing a step is not doing it, so there is nothing to
/// conclude: the item is left `pending` with a walkthrough whose remaining steps
/// happen to all be done, which is the same state a reopened item is in and one the
/// invariant permits. Completing the item is a separate call, and the caller's
/// decision. The reasoning is set out in
/// [`status_rules`](crate::services::support::status_rules).
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`], [`ApiError::StepNotFound`], or a datastore
/// failure.
pub async fn execute(pool: &PgPool, workspace: &WorkspaceId, id: StepId) -> Result<(), ApiError> {
    let mut transaction = pool.begin().await?;

    ensure_workspace(&mut *transaction, workspace).await?;

    // Resolves the workspace partition and locks the parent item, so a concurrent
    // completion cannot be reading this step's status while it disappears.
    require_step(&mut transaction, workspace, id).await?;

    step::write::delete(&mut *transaction, id).await?;

    transaction.commit().await?;

    Ok(())
}
