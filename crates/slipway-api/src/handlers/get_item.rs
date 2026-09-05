//! `GET /v1/items/{id}`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiPath, ApiQuery, WorkspaceHeader};
use crate::models::item_id::ItemId;
use crate::models::requests::WorkspaceQuery;
use crate::models::responses::payloads::ItemPayload;
use crate::models::responses::ItemResponse;
use crate::registration::ApiState;
use crate::services::items::get_item;

/// Handles `GET /v1/items/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    get,
    path = "/v1/items/{id}",
    operation_id = "get_item",
    tag = "items",
    summary = "Read one item with its walkthrough",
    description = "\
Call this to read the steps of an item — `list_items` deliberately omits them. Steps \
come back in order and in every status, so a half-finished walkthrough reads as it \
actually stands.

The item must be in the request's workspace. An id from another workspace returns \
`404`, identical to an id that does not exist: the partition does not leak.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = ItemId, Path, description = "The item to read."),
    ),
    responses(
        (status = 200, description = "The item and its steps.", body = Data<ItemPayload>),
        (status = 400, description = "No workspace was supplied, or it does not exist.", body = ErrorEnvelope),
        (status = 404, description = "No such item in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn get_item(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<ItemId>,
) -> Result<Json<Data<ItemPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    let detail = get_item::execute(&state.pool, &workspace, id).await?;

    Ok(Json(Data::new(ItemPayload {
        item: ItemResponse::from(detail),
    })))
}
