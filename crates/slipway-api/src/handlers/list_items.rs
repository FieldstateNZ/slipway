//! `GET /v1/items`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiQuery, WorkspaceHeader};
use crate::models::requests::ListItemsQuery;
use crate::models::responses::payloads::ItemsPayload;
use crate::models::responses::ItemSummaryResponse;
use crate::registration::ApiState;
use crate::services::items::list_items;

/// Handles `GET /v1/items`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    get,
    path = "/v1/items",
    operation_id = "list_items",
    tag = "items",
    summary = "List a workspace's items",
    description = "\
The general-purpose read: use it to show what is on the list, or to find an item's id \
before operating on it. Returns items without their steps, only tallies \
(`step_count`, `steps_done`); fetch `get_item` for the walkthrough.

**`status` defaults to `pending`, so finished items are not returned unless you ask.** \
Pass `status=done` for only finished items, or `status=all` for both. If you are \
looking for an item a user says they completed and it is not here, that default is \
almost certainly why.

To answer \"what should I do next?\", prefer `get_next` — it returns the single \
lowest-ordered pending item and its first pending step in one call.",
    params(WorkspaceHeader, ListItemsQuery),
    responses(
        (status = 200, description = "Matching items, ordered by `order` ascending.", body = Data<ItemsPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or a query parameter is unknown or malformed.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn list_items(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<ListItemsQuery>,
) -> Result<Json<Data<ItemsPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    let items = list_items::execute(&state.pool, &workspace, &query).await?;

    Ok(Json(Data::new(ItemsPayload {
        items: items.into_iter().map(ItemSummaryResponse::from).collect(),
    })))
}
