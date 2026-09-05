//! `PATCH /v1/steps/{id}`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiJson, ApiPath, ApiQuery, WorkspaceHeader};
use crate::models::requests::{UpdateStepRequest, WorkspaceQuery};
use crate::models::responses::payloads::StepPayload;
use crate::models::step_id::StepId;
use crate::registration::ApiState;
use crate::services::steps::update_step;

/// Handles `PATCH /v1/steps/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    patch,
    path = "/v1/steps/{id}",
    operation_id = "update_step",
    tag = "steps",
    summary = "Update a step's fields",
    description = "\
Send only the fields that change. `body` can be cleared by sending it as `null`.

`status` reaches beyond the step, in both directions. Setting it to `done` runs the same \
rule as `complete_step`: if it was the item's last pending step, the item is completed in \
the same transaction. Setting it back to `pending` runs that rule in reverse and reopens \
a `done` item, because a finished item cannot have an outstanding step. Either way, the \
returned `item` shows where the item ended up.

Prefer `complete_step` when the intent is simply \"this step is done\" — it also hands \
back the next pending step, saving a round trip.

Steps are addressed globally, but the step's parent item must be in the request's \
workspace; otherwise this returns `404`.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = StepId, Path, description = "The step to update."),
    ),
    request_body = UpdateStepRequest,
    responses(
        (status = 200, description = "The step as it now stands, and its parent item.", body = Data<StepPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or a field is unknown or invalid.", body = ErrorEnvelope),
        (status = 404, description = "No such step, or its item is in another workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn update_step(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<StepId>,
    ApiJson(request): ApiJson<UpdateStepRequest>,
) -> Result<Json<Data<StepPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(
        request.workspace.as_ref(),
        query.workspace.as_ref(),
        header.as_ref(),
    )?;

    let updated = update_step::execute(&state.pool, &workspace, id, &request).await?;

    Ok(Json(Data::new(StepPayload {
        step: updated.step.into(),
        item: updated.item.into(),
    })))
}
