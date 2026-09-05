//! `POST /v1/items/{id}/complete`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiPath, ApiQuery, WorkspaceHeader};
use crate::logging;
use crate::models::item_id::ItemId;
use crate::models::requests::WorkspaceQuery;
use crate::models::responses::payloads::ItemPayload;
use crate::models::responses::ItemResponse;
use crate::registration::ApiState;
use crate::services::items::complete_item;

/// Handles `POST /v1/items/{id}/complete`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/items/{id}/complete",
    operation_id = "complete_item",
    tag = "items",
    summary = "Complete an item and all its pending steps",
    description = "\
Call this when the whole item is done, including any steps still marked pending — they \
are all completed in the same transaction. If instead the user has finished one step of \
several, call `complete_step`: it completes just that step, hands back the next one, and \
completes the item by itself once the last step is done.

Idempotent: completing an already-finished item succeeds and changes nothing, so a \
retry after an uncertain response is safe.

Needs no request body.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = ItemId, Path, description = "The item to complete."),
    ),
    responses(
        (status = 200, description = "The completed item, with every step now done.", body = Data<ItemPayload>),
        (status = 400, description = "No workspace was supplied, or it does not exist.", body = ErrorEnvelope),
        (status = 404, description = "No such item in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn complete_item(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<ItemId>,
) -> Result<Json<Data<ItemPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    let detail = complete_item::execute(&state.pool, &workspace, id).await?;

    logging::item_completed(&workspace, id, detail.steps.len());

    Ok(Json(Data::new(ItemPayload {
        item: ItemResponse::from(detail),
    })))
}
