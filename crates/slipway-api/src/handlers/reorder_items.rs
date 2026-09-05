//! `POST /v1/items/reorder`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiJson, ApiQuery, WorkspaceHeader};
use crate::logging;
use crate::models::requests::{ReorderItemsRequest, WorkspaceQuery};
use crate::models::responses::payloads::ItemsPayload;
use crate::models::responses::ItemSummaryResponse;
use crate::registration::ApiState;
use crate::services::items::reorder_items;

/// Handles `POST /v1/items/reorder`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/items/reorder",
    operation_id = "reorder_items",
    tag = "items",
    summary = "Rewrite the order of a workspace's items",
    description = "\
Use this to set priority: the ids you send are placed first, in the order you send \
them. The list does not have to be complete — items you leave out keep their order \
relative to each other and are placed after everything you named. So moving one item \
to the top is a single-element array, not a full listing.

All ids must already be in this workspace; one that is not fails the entire reorder \
with `400`, leaving the order untouched. A repeated id is also rejected, since it has \
no single position.

To nudge one item without renumbering the list, `update_item` with an explicit `order` \
is cheaper: append with `max + 1`, or insert between two neighbours with the midpoint \
of their orders.",
    params(WorkspaceHeader, WorkspaceQuery),
    request_body = ReorderItemsRequest,
    responses(
        (status = 200, description = "Every item in the workspace, in its new order.", body = Data<ItemsPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or an id is repeated or not in this workspace.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn reorder_items(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiJson(request): ApiJson<ReorderItemsRequest>,
) -> Result<Json<Data<ItemsPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(
        request.workspace.as_ref(),
        query.workspace.as_ref(),
        header.as_ref(),
    )?;

    let items = reorder_items::execute(&state.pool, &workspace, &request).await?;

    logging::items_reordered(&workspace, request.item_ids.len(), items.len());

    Ok(Json(Data::new(ItemsPayload {
        items: items.into_iter().map(ItemSummaryResponse::from).collect(),
    })))
}
