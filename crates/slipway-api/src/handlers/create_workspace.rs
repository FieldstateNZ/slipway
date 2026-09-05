//! `POST /v1/workspaces`

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::ApiJson;
use crate::logging;
use crate::models::requests::CreateWorkspaceRequest;
use crate::models::responses::payloads::WorkspacePayload;
use crate::registration::ApiState;
use crate::services::workspaces::create_workspace;

/// Handles `POST /v1/workspaces`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/workspaces",
    operation_id = "create_workspace",
    tag = "workspaces",
    summary = "Create a workspace",
    description = "\
Call this only to set up a genuinely new partition of the list — a separate client, \
product, or context whose items should never appear alongside the others. Do not call \
it to group work inside an existing workspace: that is what the free-text `project` \
label on an item is for, and it needs no setup call. The id is chosen by the caller \
and is immutable, because every item points at it.",
    request_body = CreateWorkspaceRequest,
    responses(
        (status = 201, description = "The workspace was created.", body = Data<WorkspacePayload>),
        (status = 400, description = "The id is not a valid slug, or a field is missing or unknown.", body = ErrorEnvelope),
        (status = 409, description = "A workspace with this id already exists.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn create_workspace(
    State(state): State<ApiState>,
    ApiJson(request): ApiJson<CreateWorkspaceRequest>,
) -> Result<(StatusCode, Json<Data<WorkspacePayload>>), ApiError> {
    let workspace = create_workspace::execute(&state.pool, request).await?;

    logging::workspace_created(&workspace.id);

    Ok((
        StatusCode::CREATED,
        Json(Data::new(WorkspacePayload {
            workspace: workspace.into(),
        })),
    ))
}
