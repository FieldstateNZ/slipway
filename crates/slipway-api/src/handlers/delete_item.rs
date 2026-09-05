//! `DELETE /v1/items/{id}`

use axum::extract::State;
use axum::http::StatusCode;

use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiPath, ApiQuery, WorkspaceHeader};
use crate::logging;
use crate::models::item_id::ItemId;
use crate::models::requests::WorkspaceQuery;
use crate::registration::ApiState;
use crate::services::items::delete_item;

/// Handles `DELETE /v1/items/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    delete,
    path = "/v1/items/{id}",
    operation_id = "delete_item",
    tag = "items",
    summary = "Delete an item and its steps",
    description = "\
Destructive and not recoverable: deleting an item cascades to its steps, and there is \
no archive or soft-delete. If the intent is \"this is finished\", call `complete_item` \
instead — that keeps the record. Delete is for work that should never have been on the \
list.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = ItemId, Path, description = "The item to delete."),
    ),
    responses(
        (status = 204, description = "The item and its steps were deleted."),
        (status = 400, description = "No workspace was supplied, or it does not exist.", body = ErrorEnvelope),
        (status = 404, description = "No such item in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn delete_item(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<ItemId>,
) -> Result<StatusCode, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    delete_item::execute(&state.pool, &workspace, id).await?;

    logging::item_deleted(&workspace, id);

    Ok(StatusCode::NO_CONTENT)
}
