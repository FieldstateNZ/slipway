//! `GET /v1/next`

use axum::extract::State;
use axum::Json;

use crate::envelope::Data;
use crate::errors::{ApiError, ErrorEnvelope};
use crate::extract::workspace_scope;
use crate::extract::{ApiQuery, WorkspaceHeader};
use crate::models::requests::NextQuery;
use crate::models::responses::payloads::NextPayload;
use crate::models::responses::{ItemSummaryResponse, StepResponse};
use crate::registration::ApiState;
use crate::services::focus::next;

/// Handles `GET /v1/next`.
///
/// # Errors
///
/// Any [`ApiError`]. Which HTTP statuses that becomes is documented in the
/// `responses` block below, which is the authoritative list because it is what the
/// OpenAPI document publishes.
#[utoipa::path(
    get,
    path = "/v1/next",
    operation_id = "get_next",
    tag = "focus",
    summary = "The next thing to do",
    description = "\
The right call for \"what should I work on?\" or \"what's next?\". Returns the \
lowest-ordered pending item and that item's first pending step — one item, one step, in \
one round trip. Prefer this over `list_items` for that question: it needs no filtering, \
no sorting, and no interpretation on the caller's side.

Both fields are `null` when the filtered list is clear. An item with `next_step` set to \
`null` is a normal answer, not a contradiction: it is a single line to do with no \
walkthrough under it.

Filtering by `subject` narrows this to one identity's work, which is usually what you \
want when acting on someone's behalf.",
    params(WorkspaceHeader, NextQuery),
    responses(
        (status = 200, description = "The next item and step, or nulls when nothing is pending.", body = Data<NextPayload>),
        (status = 400, description = "No workspace was supplied, the workspace does not exist, or a query parameter is unknown.", body = ErrorEnvelope),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn get_next(
    State(state): State<ApiState>,
    WorkspaceHeader(header): WorkspaceHeader,
    ApiQuery(query): ApiQuery<NextQuery>,
) -> Result<Json<Data<NextPayload>>, ApiError> {
    let workspace = workspace_scope::resolve(None, query.workspace.as_ref(), header.as_ref())?;

    let focus = next::execute(&state.pool, &workspace, &query).await?;

    Ok(Json(Data::new(NextPayload {
        item: focus.item.map(ItemSummaryResponse::from),
        next_step: focus.next_step.map(StepResponse::from),
    })))
}
