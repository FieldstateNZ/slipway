//! `DELETE /v1/steps/{id}`

use axum::extract::State;
use axum::http::StatusCode;

use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiPath, ApiQuery, WorkspaceHeader};
use crate::models::requests::WorkspaceQuery;
use crate::models::step_id::StepId;
use crate::registration::ApiState;
use crate::services::steps::delete_step;

/// Handles `DELETE /v1/steps/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    delete,
    path = "/v1/steps/{id}",
    operation_id = "delete_step",
    tag = "steps",
    summary = "Delete a step",
    description = "\
Removes the step outright; not recoverable. If the step was actually done, call \
`complete_step` instead — deleting it loses the record that it happened.

Deleting a step never changes the parent item's status, even when it was the last pending \
step. Removing a step is not doing it, so there is nothing to conclude from it: the item \
stays `pending` with a walkthrough whose remaining steps happen to all be done. Complete \
the item explicitly if that is what you mean.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = StepId, Path, description = "The step to delete."),
    ),
    responses(
        (status = 204, description = "The step was deleted."),
        (status = 400, description = "No workspace was supplied, or it does not exist.", body = ErrorEnvelope),
        (status = 404, description = "No such step, or its item is in another workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn delete_step(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<StepId>,
) -> Result<StatusCode, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    delete_step::execute(&state.pool, &workspace, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
