//! The `X-Slipway-Workspace` header.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use utoipa::openapi::path::{Parameter, ParameterBuilder, ParameterIn};
use utoipa::openapi::{schema::Type, ObjectBuilder, Required};

use crate::errors::ApiError;
use crate::models::workspace_id::WorkspaceId;

/// The header that carries the workspace on item- and step-scoped requests.
pub const WORKSPACE_HEADER: &str = "X-Slipway-Workspace";

/// What the OpenAPI document says about that header, in one place. Every scoped
/// operation declares the same parameter, and a gateway reads this text to work out
/// what to send.
const WORKSPACE_HEADER_DESCRIPTION: &str = "\
The workspace to scope this request to, e.g. `fieldstate`. Every item and step \
operation is scoped to exactly one workspace and nothing crosses between them. \
May be overridden by a `workspace` query parameter, or by a `workspace` field in \
the request body — body wins, then query, then this header. If none of the three \
is supplied the request fails with `400 bad_request`.";

/// The workspace named by the header, if any.
///
/// `Option`, not a required value, because the header is only one of three ways to
/// say which workspace a request means. Turning "none of the three" into an error is
/// [`workspace_scope::resolve`](crate::extract::workspace_scope::resolve)'s job — it
/// is the only place that can see all three at once.
///
/// A malformed value fails here rather than later: a header that is not a slug cannot
/// name a workspace, whatever the query and body say.
#[derive(Debug, Clone, Default)]
pub struct WorkspaceHeader(
    /// The parsed workspace id, or `None` when the header was absent.
    pub Option<WorkspaceId>,
);

impl<S> FromRequestParts<S> for WorkspaceHeader
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let Some(value) = parts.headers.get(WORKSPACE_HEADER) else {
            return Ok(Self(None));
        };

        let text = value
            .to_str()
            .map_err(|_| ApiError::BadRequest(format!("{WORKSPACE_HEADER} must be valid ASCII")))?;

        Ok(Self(Some(WorkspaceId::parse(text)?)))
    }
}

impl utoipa::IntoParams for WorkspaceHeader {
    /// Declares the header as an explicit parameter.
    ///
    /// Written by hand rather than derived because the extractor holds an
    /// `Option<WorkspaceId>` and the document needs to describe a *header* called
    /// `X-Slipway-Workspace`. Doing it here means the fifteen scoped operations each
    /// reference one `params(WorkspaceHeader, …)` entry instead of repeating the
    /// declaration — and none of them can be the one that forgets it.
    fn into_params(_parameter_in_provider: impl Fn() -> Option<ParameterIn>) -> Vec<Parameter> {
        vec![ParameterBuilder::new()
            .name(WORKSPACE_HEADER)
            .parameter_in(ParameterIn::Header)
            .required(Required::False)
            .description(Some(WORKSPACE_HEADER_DESCRIPTION))
            .schema(Some(
                ObjectBuilder::new()
                    .schema_type(Type::String)
                    .examples([serde_json::json!("fieldstate")]),
            ))
            .build()]
    }
}
