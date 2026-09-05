//! `POST /v1/items/{id}/steps/reorder`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiJson, ApiPath, ApiQuery, WorkspaceHeader};
use crate::models::item_id::ItemId;
use crate::models::requests::{ReorderStepsRequest, WorkspaceQuery};
use crate::models::responses::payloads::StepsPayload;
use crate::models::responses::StepResponse;
use crate::registration::ApiState;
use crate::services::steps::reorder_steps;

/// Handles `POST /v1/items/{id}/steps/reorder`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/items/{id}/steps/reorder",
    operation_id = "reorder_steps",
    tag = "steps",
    summary = "Rewrite the order of one item's steps",
    description = "\
Same semantics as `reorder_items`, scoped to the item in the path: the ids you send lead, \
in the order you send them, and steps you leave out keep their relative order behind \
them. Use it when a walkthrough was written in the wrong sequence.

Every id must belong to this item; one that does not fails the whole reorder with `400`. \
Repeated ids are rejected.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = ItemId, Path, description = "The item whose steps are being reordered."),
    ),
    request_body = ReorderStepsRequest,
    responses(
        (status = 200, description = "The item's steps, in their new order.", body = Data<StepsPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or an id is repeated or not in this item.", body = ErrorEnvelope),
        (status = 404, description = "No such item in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn reorder_steps(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(item_id): ApiPath<ItemId>,
    ApiJson(request): ApiJson<ReorderStepsRequest>,
) -> Result<Json<Data<StepsPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(
        request.workspace.as_ref(),
        query.workspace.as_ref(),
        header.as_ref(),
    )?;

    let steps = reorder_steps::execute(&state.pool, &workspace, item_id, &request).await?;

    Ok(Json(Data::new(StepsPayload {
        steps: steps.into_iter().map(StepResponse::from).collect(),
    })))
}
