//! The query string of `GET /v1/next`.

use crate::models::project::Project;
use crate::models::requests::validate::Validate;
use crate::models::subject::Subject;
use crate::models::workspace_id::WorkspaceId;

/// Filters for the focus read.
///
/// There is no `status` filter here: "what's next" only ever means pending work,
/// so the endpoint would have nothing to do with any other value.
#[derive(Debug, Default, serde::Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct NextQuery {
    /// Workspace to look in. Overrides the `X-Slipway-Workspace` header.
    #[param(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// Only consider items belonging to this subject.
    #[param(value_type = Option<String>, example = "sub:xyz")]
    #[serde(default)]
    pub subject: Option<Subject>,
    /// Only consider items carrying this project label.
    #[param(value_type = Option<String>, example = "workspec")]
    #[serde(default)]
    pub project: Option<Project>,
}

impl Validate for NextQuery {}
