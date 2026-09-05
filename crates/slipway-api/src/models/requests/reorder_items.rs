//! Body of `POST /v1/items/reorder`.

use std::collections::HashSet;

use crate::models::item_id::ItemId;
use crate::models::requests::limits::MAX_REORDER_IDS;
use crate::models::requests::validate::Validate;
use crate::models::value_error::ValueError;
use crate::models::workspace_id::WorkspaceId;

/// Rewrites the order of items within a workspace.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderItemsRequest {
    /// Workspace whose items are being reordered. Overrides the header and query
    /// parameter.
    #[schema(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// The ids to place, in their new order. Every id must already belong to
    /// this workspace; one that does not fails the whole request with `400`.
    ///
    /// The list does not have to be complete. Items left out keep their existing
    /// relative order and are placed after every id named here.
    #[schema(min_items = 1, max_items = 5000)]
    pub item_ids: Vec<ItemId>,
}

impl Validate for ReorderItemsRequest {
    /// # Errors
    ///
    /// A [`ValueError`] when `item_ids` is empty, longer than
    /// [`MAX_REORDER_IDS`], or names the same id twice. A repeated id has no
    /// single correct position, so it is rejected rather than resolved by a rule
    /// nobody would guess.
    fn validate(&self) -> Result<(), ValueError> {
        if self.item_ids.is_empty() {
            return Err(ValueError::blank("item_ids"));
        }

        if self.item_ids.len() > MAX_REORDER_IDS {
            return Err(ValueError::too_many(
                "item_ids",
                MAX_REORDER_IDS,
                self.item_ids.len(),
            ));
        }

        let mut seen = HashSet::with_capacity(self.item_ids.len());
        for id in &self.item_ids {
            if !seen.insert(id) {
                return Err(ValueError::duplicate("item_ids", &id.to_string()));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(item_ids: Vec<ItemId>) -> ReorderItemsRequest {
        ReorderItemsRequest {
            workspace: None,
            item_ids,
        }
    }

    #[test]
    fn accepts_a_set_of_distinct_ids() {
        assert!(request(vec![ItemId::new(), ItemId::new()])
            .validate()
            .is_ok());
    }

    #[test]
    fn rejects_an_empty_list() {
        assert!(request(Vec::new()).validate().is_err());
    }

    #[test]
    fn rejects_a_repeated_id() {
        let id = ItemId::new();
        let error = request(vec![id, id]).validate().unwrap_err();
        assert_eq!(error, ValueError::duplicate("item_ids", &id.to_string()));
    }
}
