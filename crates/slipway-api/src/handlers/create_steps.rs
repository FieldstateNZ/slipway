//! `POST /v1/items/{id}/steps`

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiJson, ApiPath, ApiQuery, WorkspaceHeader};
use crate::logging;
use crate::models::item_id::ItemId;
use crate::models::requests::{CreateStepsRequest, WorkspaceQuery};
use crate::models::responses::payloads::CreatedStepsPayload;
use crate::models::responses::StepResponse;
use crate::registration::ApiState;
use crate::services::steps::create_steps;

/// Handles `POST /v1/items/{id}/steps`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/items/{id}/steps",
    operation_id = "create_steps",
    tag = "steps",
    summary = "Append steps to an existing walkthrough",
    description = "\
For growing a walkthrough that already exists. When creating a new item, send its steps \
inline on `create_item` instead — that way the item and its steps are one atomic write.

Steps are appended after every existing step, in the order supplied.

**Appending a pending step to a `done` item reopens the item.** A finished item with an \
outstanding step would contradict itself, and adding a step is a statement that there is \
more to do. The returned `item` shows the resulting status, so check it if you did not \
expect the item to reopen.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = ItemId, Path, description = "The item to append to."),
    ),
    request_body = CreateStepsRequest,
    responses(
        (status = 201, description = "The steps that were created, and the parent item as it now stands.", body = Data<CreatedStepsPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or `steps` is empty, too long, or malformed.", body = ErrorEnvelope),
        (status = 404, description = "No such item in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn create_steps(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(item_id): ApiPath<ItemId>,
    ApiJson(request): ApiJson<CreateStepsRequest>,
) -> Result<(StatusCode, Json<Data<CreatedStepsPayload>>), ApiError> {
    let workspace = workspace_scope::resolve(
        request.workspace.as_ref(),
        query.workspace.as_ref(),
        header.as_ref(),
    )?;

    let appended = create_steps::execute(&state.pool, &workspace, item_id, &request).await?;

    logging::steps_appended(&workspace, item_id, appended.steps.len());

    Ok((
        StatusCode::CREATED,
        Json(Data::new(CreatedStepsPayload {
            steps: appended.steps.into_iter().map(StepResponse::from).collect(),
            item: appended.item.into(),
        })),
    ))
}
