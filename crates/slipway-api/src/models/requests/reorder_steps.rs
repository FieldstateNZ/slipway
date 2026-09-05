//! Body of `POST /v1/items/{id}/steps/reorder`.

use std::collections::HashSet;

use crate::models::requests::limits::MAX_REORDER_IDS;
use crate::models::requests::validate::Validate;
use crate::models::step_id::StepId;
use crate::models::value_error::ValueError;
use crate::models::workspace_id::WorkspaceId;

/// Rewrites the order of steps within one item.
///
/// Same semantics as the item reorder, scoped to the item in the path: ids must
/// belong to that item, and steps left out keep their relative order after the
/// ones named here.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderStepsRequest {
    /// Workspace the parent item is expected to be in. Overrides the header and
    /// query parameter.
    #[schema(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// The step ids to place, in their new order. Every id must belong to the
    /// item in the path; one that does not fails the whole request with `400`.
    #[schema(min_items = 1, max_items = 5000)]
    pub step_ids: Vec<StepId>,
}

impl Validate for ReorderStepsRequest {
    /// # Errors
    ///
    /// A [`ValueError`] when `step_ids` is empty, longer than
    /// [`MAX_REORDER_IDS`], or names the same id twice.
    fn validate(&self) -> Result<(), ValueError> {
        if self.step_ids.is_empty() {
            return Err(ValueError::blank("step_ids"));
        }

        if self.step_ids.len() > MAX_REORDER_IDS {
            return Err(ValueError::too_many(
                "step_ids",
                MAX_REORDER_IDS,
                self.step_ids.len(),
            ));
        }

        let mut seen = HashSet::with_capacity(self.step_ids.len());
        for id in &self.step_ids {
            if !seen.insert(id) {
                return Err(ValueError::duplicate("step_ids", &id.to_string()));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_repeated_id() {
        let id = StepId::new();
        let request = ReorderStepsRequest {
            workspace: None,
            step_ids: vec![id, id],
        };

        assert_eq!(
            request.validate().unwrap_err(),
            ValueError::duplicate("step_ids", &id.to_string())
        );
    }
}
