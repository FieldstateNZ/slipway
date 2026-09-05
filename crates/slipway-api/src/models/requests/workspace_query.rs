//! The query string of every scoped operation that takes no other parameters.

use crate::models::requests::validate::Validate;
use crate::models::workspace_id::WorkspaceId;

/// Carries nothing but the optional workspace override.
///
/// Used by the scoped operations whose only input is the path — reads, deletes,
/// and the completion endpoints. It exists so those routes accept `?workspace=`
/// just like the others: a caller that cannot set headers should not be locked
/// out of half the API.
#[derive(Debug, Default, serde::Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct WorkspaceQuery {
    /// Workspace to scope this request to. Overrides the `X-Slipway-Workspace`
    /// header; a `workspace` field in the request body overrides both.
    #[param(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
}

impl Validate for WorkspaceQuery {}
