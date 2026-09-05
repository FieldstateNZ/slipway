//! `GET /v1/workspaces`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::models::responses::payloads::WorkspacesPayload;
use crate::models::responses::WorkspaceResponse;
use crate::registration::ApiState;
use crate::services::workspaces::list_workspaces;

/// Handles `GET /v1/workspaces`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    get,
    path = "/v1/workspaces",
    operation_id = "list_workspaces",
    tag = "workspaces",
    summary = "List every workspace",
    description = "\
Call this first, before any item or step operation, to discover which workspace ids \
exist. Every item and step request must name one of them, and naming one that does \
not exist fails with `400 bad_request`. Workspaces are hard partitions: nothing is \
shared or visible between them, so there is no way to list items across two. Not \
paginated — workspaces are created by hand and there are only ever a handful.",
    responses(
        (status = 200, description = "Every workspace, ordered by id.", body = Data<WorkspacesPayload>),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn list_workspaces(
    State(state): State<ApiState>,
) -> Result<Json<Data<WorkspacesPayload>>, ApiError> {
    let workspaces = list_workspaces::execute(&state.pool).await?;

    Ok(Json(Data::new(WorkspacesPayload {
        workspaces: workspaces
            .into_iter()
            .map(WorkspaceResponse::from)
            .collect(),
    })))
}
