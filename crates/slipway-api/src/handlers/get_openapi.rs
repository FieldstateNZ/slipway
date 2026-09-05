//! `GET /v1/openapi.json`

use axum::Json;
use utoipa::OpenApi;

use crate::errors::ErrorEnvelope;
use crate::openapi::ApiDoc;

/// Handles `GET /v1/openapi.json`.
///
/// The one response in this service that is **not** wrapped in the `{ "data": … }`
/// envelope. It has to be a valid OpenAPI document — a gateway feeds the body straight
/// to a parser, and a wrapper would make it something else that merely contains one.
#[utoipa::path(
    get,
    path = "/v1/openapi.json",
    operation_id = "get_openapi",
    tag = "meta",
    summary = "This API's OpenAPI 3.1 description",
    description = "\
Fetch this to discover the API rather than assuming its shape. It is generated from the \
service's own code, so it describes the build that served it, and it is the document a \
gateway is expected to load at startup.

Returned unwrapped — this response is the OpenAPI document itself, not a payload inside \
the `data` envelope every other operation uses.",
    responses(
        (status = 200, description = "The OpenAPI 3.1 document describing every operation.", content_type = "application/json"),
        (status = 500, description = "The service failed. The cause is logged; the body carries the `internal` code and no further detail.", body = ErrorEnvelope),
    ),
)]
pub async fn get_openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
