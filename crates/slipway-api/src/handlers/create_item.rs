//! `POST /v1/items`

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiJson, ApiQuery, WorkspaceHeader};
use crate::logging;
use crate::models::requests::{CreateItemRequest, WorkspaceQuery};
use crate::models::responses::payloads::ItemPayload;
use crate::models::responses::ItemResponse;
use crate::registration::ApiState;
use crate::services::items::create_item;

/// Handles `POST /v1/items`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    post,
    path = "/v1/items",
    operation_id = "create_item",
    tag = "items",
    summary = "Create an item, with its walkthrough inline",
    description = "\
**Supply the whole walkthrough in `steps` on this call.** Doing so is strongly \
preferred over creating the item and then appending steps: the item and every step \
land in one transaction, so there is no moment at which the item exists without its \
walkthrough, and nothing to clean up if a follow-up call never happens. Steps take \
their order from their position in the array — write them in the order they should be \
done.

`subject` is required: it records which identity the item belongs to. It is not \
authenticated and not enforced, so state it accurately rather than guessing — a wrong \
subject makes the item invisible to that identity's filtered reads.

The item is appended to the end of the workspace's list. Use `reorder_items` to move \
it, or `update_item` with an explicit `order`.",
    params(WorkspaceHeader, WorkspaceQuery),
    request_body = CreateItemRequest,
    responses(
        (status = 201, description = "The item and its steps were created.", body = Data<ItemPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or a field is missing, unknown, or invalid.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn create_item(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<WorkspaceQuery>,
    ApiJson(request): ApiJson<CreateItemRequest>,
) -> Result<(StatusCode, Json<Data<ItemPayload>>), ApiError> {
    let workspace = workspace_scope::resolve(
        request.workspace.as_ref(),
        query.workspace.as_ref(),
        header.as_ref(),
    )?;

    let step_count = request.steps.len();
    let detail = create_item::execute(&state.pool, &workspace, request).await?;

    logging::item_created(&workspace, detail.item.id, step_count);

    Ok((
        StatusCode::CREATED,
        Json(Data::new(ItemPayload {
            item: ItemResponse::from(detail),
        })),
    ))
}
