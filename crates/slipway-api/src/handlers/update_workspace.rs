//! `PATCH /v1/workspaces/{id}`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::{ApiJson, ApiPath};
use crate::models::requests::UpdateWorkspaceRequest;
use crate::models::responses::payloads::WorkspacePayload;
use crate::models::workspace_id::WorkspaceId;
use crate::registration::ApiState;
use crate::services::workspaces::update_workspace;

/// Handles `PATCH /v1/workspaces/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    patch,
    path = "/v1/workspaces/{id}",
    operation_id = "update_workspace",
    tag = "workspaces",
    summary = "Rename a workspace",
    description = "\
Changes the display name only. The id cannot be changed by any operation: every item \
row points at it, so a new id would be a migration rather than an edit. To move to a \
different id, create the new workspace and recreate the items in it.",
    params(("id" = String, Path, description = "The workspace slug to rename.", example = "karo")),
    request_body = UpdateWorkspaceRequest,
    responses(
        (status = 200, description = "The workspace was renamed.", body = Data<WorkspacePayload>),
        (status = 400, description = "The name is blank, too long, or a field is unknown.", body = ErrorEnvelope),
        (status = 404, description = "No workspace with this id.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn update_workspace(
    State(state): State<ApiState>,
    ApiPath(id): ApiPath<WorkspaceId>,
    ApiJson(request): ApiJson<UpdateWorkspaceRequest>,
) -> Result<Json<Data<WorkspacePayload>>, ApiError> {
    let workspace = update_workspace::execute(&state.pool, &id, request).await?;

    Ok(Json(Data::new(WorkspacePayload {
        workspace: workspace.into(),
    })))
}
