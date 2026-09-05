//! `POST /v1/steps/{id}/complete`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiPath, ApiQuery, WorkspaceHeader};
use crate::logging;
use crate::models::requests::WorkspaceQuery;
use crate::models::responses::payloads::CompleteStepPayload;
use crate::models::responses::StepResponse;
use crate::models::status::Status;
use crate::models::step_id::StepId;
use crate::registration::ApiState;
use crate::services::steps::complete_step;

/// Handles `POST /v1/steps/{id}/complete`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/steps/{id}/complete",
    operation_id = "complete_step",
    tag = "steps",
    summary = "Complete a step and get the next one",
    description = "\
The call to make while working through a walkthrough. It marks the step done and hands \
back `next_step` — the item's next pending step — so there is no need to re-read the item \
or work out what follows.

If this was the item's last pending step, the item is completed in the same transaction: \
`next_step` comes back `null` and `item.status` is `done`. The two always agree, because \
both are read inside that transaction.

Idempotent: completing an already-done step succeeds, changes nothing, and still reports \
what is next.

Needs no request body.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = StepId, Path, description = "The step to complete."),
    ),
    responses(
        (status = 200, description = "The completed step, the next pending step if any, and the parent item.", body = Data<CompleteStepPayload>),
        (status = 400, description = "No workspace was supplied, or it does not exist.", body = ErrorEnvelope),
        (status = 404, description = "No such step, or its item is in another workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn complete_step(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<StepId>,
) -> Result<Json<Data<CompleteStepPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    let completed = complete_step::execute(&state.pool, &workspace, id).await?;

    logging::step_completed(&workspace, id, completed.item.item.status == Status::Done);

    Ok(Json(Data::new(CompleteStepPayload {
        step: completed.step.into(),
        next_step: completed.next_step.map(StepResponse::from),
        item: completed.item.into(),
    })))
}
