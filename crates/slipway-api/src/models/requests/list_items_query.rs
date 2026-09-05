//! The query string of `GET /v1/items`.

use crate::models::project::Project;
use crate::models::requests::validate::Validate;
use crate::models::status_filter::StatusFilter;
use crate::models::subject::Subject;
use crate::models::workspace_id::WorkspaceId;

/// Filters for the item list.
///
/// All filters are exact-match and combine with AND. Omitting one means "do not
/// filter on it" — except `status`, whose default is `pending` rather than
/// "everything".
#[derive(Debug, Default, serde::Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListItemsQuery {
    /// Workspace to list. Overrides the `X-Slipway-Workspace` header.
    #[param(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// Only items carrying exactly this project label.
    #[param(value_type = Option<String>, example = "workspec")]
    #[serde(default)]
    pub project: Option<Project>,
    /// Which statuses to include. **Defaults to `pending`: finished items are
    /// left out unless asked for.** Send `done` for only finished items, or
    /// `all` for both.
    #[serde(default)]
    pub status: StatusFilter,
    /// Only items belonging to exactly this subject.
    #[param(value_type = Option<String>, example = "sub:xyz")]
    #[serde(default)]
    pub subject: Option<Subject>,
}

impl Validate for ListItemsQuery {}
