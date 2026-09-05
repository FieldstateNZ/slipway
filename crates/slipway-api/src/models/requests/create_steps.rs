//! Body of `POST /v1/items/{id}/steps`.

use crate::models::requests::limits::MAX_STEPS_PER_REQUEST;
use crate::models::requests::new_step::NewStep;
use crate::models::requests::validate::Validate;
use crate::models::value_error::ValueError;
use crate::models::workspace_id::WorkspaceId;

/// Appends steps to an existing item's walkthrough.
///
/// Prefer supplying steps inline on `POST /v1/items` when creating a new item —
/// this endpoint is for growing a walkthrough that already exists.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateStepsRequest {
    /// Workspace the parent item is expected to be in. Overrides the header and
    /// query parameter.
    #[schema(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// The steps to append, in the order they should be done. They are placed
    /// after every existing step.
    #[schema(min_items = 1, max_items = 500)]
    pub steps: Vec<NewStep>,
}

impl Validate for CreateStepsRequest {
    /// # Errors
    ///
    /// [`ValueError::blank`] when `steps` is empty — appending nothing is a
    /// mistake worth reporting, not a no-op worth accepting — or
    /// [`ValueError::too_many`] when it exceeds [`MAX_STEPS_PER_REQUEST`].
    fn validate(&self) -> Result<(), ValueError> {
        if self.steps.is_empty() {
            return Err(ValueError::blank("steps"));
        }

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
