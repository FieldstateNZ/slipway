//! An item with step tallies but no steps, as returned by list and focus reads.

use chrono::{DateTime, Utc};

use crate::models::item_id::ItemId;
use crate::models::item_summary::ItemSummary;
use crate::models::status::Status;

/// An item without its steps, carrying how many steps it has and how many are
/// done.
///
/// Returned by `GET /v1/items`, `GET /v1/next`, and alongside a step wherever a
/// step operation may have changed its parent. To read the steps themselves,
/// fetch `GET /v1/items/{id}`.
///
/// Built only from an [`ItemSummary`], which carries counts straight from SQL.
/// There is deliberately no conversion from a bare [`Item`](crate::models::Item):
/// one would have to invent the tallies, and a response saying `step_count: 0`
/// for a nine-step item is worse than no response at all.
#[derive(Debug, Clone, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct ItemSummaryResponse {
    /// The item's identifier.
    pub id: ItemId,
    /// The workspace the item lives in.
    #[schema(example = "fieldstate")]
    pub workspace_id: String,
    /// The identity the item belongs to, as supplied on write.
    #[schema(example = "sub:xyz")]
    pub subject: String,
    /// Free-text grouping label, or `null` when the item has none.
    #[schema(example = "workspec")]
    pub project: Option<String>,
    /// The one-line title.
    #[schema(example = "Publishing setup for 9 packages")]
    pub title: String,
    /// `pending` or `done`.
    pub status: Status,
    /// Sort position within the workspace, ascending.
    #[schema(example = 1.0)]
    pub order: f64,
    /// How many steps the item has, in any status. `0` means the item is a bare
    /// line with no walkthrough.
    #[schema(example = 9)]
    pub step_count: i64,
    /// How many of those steps are `done`.
    #[schema(example = 2)]
    pub steps_done: i64,
    /// When the item was created (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// When the item last changed (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

impl From<ItemSummary> for ItemSummaryResponse {
    fn from(summary: ItemSummary) -> Self {
        let ItemSummary {
            item,
            step_count,
            steps_done,
        } = summary;

        Self {
            id: item.id,
            workspace_id: item.workspace_id.into(),
            subject: item.subject.into(),
            project: item.project.map(Into::into),
            title: item.title.into(),
            status: item.status,
            order: item.sort_order.value(),
            step_count,
            steps_done,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}
