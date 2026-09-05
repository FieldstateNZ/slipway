//! `PATCH /v1/items/{id}`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiJson, ApiPath, ApiQuery, WorkspaceHeader};
use crate::models::item_id::ItemId;
use crate::models::requests::{UpdateItemRequest, WorkspaceQuery};
use crate::models::responses::payloads::ItemPayload;
use crate::models::responses::ItemResponse;
use crate::registration::ApiState;
use crate::services::items::update_item;

/// Handles `PATCH /v1/items/{id}`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    patch,
    path = "/v1/items/{id}",
    operation_id = "update_item",
    tag = "items",
    summary = "Update an item's fields",
    description = "\
Send only the fields that change; anything omitted is left alone. `project` is the one \
field that can also be cleared, by sending it as `null`.

Setting `status` here has the same consequences as the completion endpoints: `done` \
also completes every pending step of the item, and `pending` reopens the item while \
leaving its steps exactly as they are — the steps record what was actually done, and \
reopening does not undo it. Prefer `complete_item` when completing is the intent; it \
says so plainly and needs no body.

An item cannot be moved between workspaces.",
    params(
        WorkspaceHeader,
        WorkspaceQuery,
        ("id" = ItemId, Path, description = "The item to update."),
    ),
    request_body = UpdateItemRequest,
    responses(
        (status = 200, description = "The item as it now stands, with its steps.", body = Data<ItemPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or a field is unknown or invalid.", body = ErrorEnvelope),
        (status = 404, description = "No such item in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn update_item(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiPath(id): ApiPath<ItemId>,
    ApiJson(request): ApiJson<UpdateItemRequest>,
) -> Result<Json<Data<ItemPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(
        request.workspace.as_ref(),
        query.workspace.as_ref(),
        header.as_ref(),
    )?;

    let detail = update_item::execute(&state.pool, &workspace, id, request).await?;

    Ok(Json(Data::new(ItemPayload {
        item: ItemResponse::from(detail),
    })))
}
