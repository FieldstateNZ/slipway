//! `DELETE /v1/workspaces/{id}`

use axum::extract::State;
use axum::http::StatusCode;

use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::ApiPath;
use crate::logging;
use crate::models::workspace_id::WorkspaceId;
use crate::registration::ApiState;
use crate::services::workspaces::delete_workspace;

/// Handles `DELETE /v1/workspaces/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    delete,
    path = "/v1/workspaces/{id}",
    operation_id = "delete_workspace",
    tag = "workspaces",
    summary = "Delete a workspace and everything in it",
    description = "\
Destructive and not recoverable through this API: deleting a workspace cascades to \
every item in it and, through those, to every step. There is no archive and no \
soft-delete. Confirm with the user before calling this — listing the workspace's items \
first is a cheap way to show them what is about to go.",
    params(("id" = String, Path, description = "The workspace slug to delete.", example = "karo")),
    responses(
        (status = 204, description = "The workspace and its contents were deleted."),
        (status = 404, description = "No workspace with this id.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn delete_workspace(
    State(state): State<ApiState>,
    ApiPath(id): ApiPath<WorkspaceId>,
) -> Result<StatusCode, ApiError> {
    delete_workspace::execute(&state.pool, &id).await?;

    logging::workspace_deleted(&id);

    Ok(StatusCode::NO_CONTENT)
}
