//! Body of `POST /v1/items`.

use crate::models::project::Project;
use crate::models::requests::limits::MAX_STEPS_PER_REQUEST;
use crate::models::requests::new_step::NewStep;
use crate::models::requests::validate::Validate;
use crate::models::subject::Subject;
use crate::models::title::Title;
use crate::models::value_error::ValueError;
use crate::models::workspace_id::WorkspaceId;

/// Creates an item, optionally with its whole walkthrough.
///
/// Supplying `steps` here is the preferred way to build a walkthrough: the item
/// and every step land in one transaction, so there is no window in which the
/// item exists without its steps, and no partial walkthrough to clean up if the
/// caller stops halfway.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateItemRequest {
    /// Workspace to create the item in. Overrides the `X-Slipway-Workspace`
    /// header and the `?workspace` query parameter when present.
    #[schema(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// The identity this item belongs to, e.g. `sub:xyz`. Required. Recorded as
    /// given and filterable, but not enforced — v0.1 has no authentication, so
    /// the caller states the subject rather than proving it.
    #[schema(value_type = String, example = "sub:xyz", max_length = 200)]
    pub subject: Subject,
    /// Optional grouping label inside the workspace, e.g. `workspec`. Free text;
    /// there is no project registry to create it in first.
    #[schema(value_type = Option<String>, example = "workspec", max_length = 200)]
    #[serde(default)]
    pub project: Option<Project>,
    /// The one-line title, e.g. `Publishing setup for 9 packages`.
    #[schema(value_type = String, example = "Publishing setup for 9 packages", max_length = 500)]
    pub title: Title,
    /// The walkthrough, in the order the steps should be done. Omit, or send an
    /// empty array, for a bare item with no steps.
    #[schema(max_items = 500)]
    #[serde(default)]
    pub steps: Vec<NewStep>,
}

impl Validate for CreateItemRequest {
    /// # Errors
    ///
    /// [`ValueError::too_many`] when more than
    /// [`MAX_STEPS_PER_REQUEST`] steps are supplied.
    fn validate(&self) -> Result<(), ValueError> {
        if self.steps.len() > MAX_STEPS_PER_REQUEST {
            return Err(ValueError::too_many(
                "steps",
                MAX_STEPS_PER_REQUEST,
                self.steps.len(),
            ));
        }

        Ok(())
    }
}
