//! The step entity — one instruction in an item's walkthrough.

use chrono::{DateTime, Utc};

use crate::models::item_id::ItemId;
use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::step_body::StepBody;
use crate::models::step_id::StepId;
use crate::models::title::Title;

/// A step row.
///
/// Steps carry no workspace or subject of their own: they inherit both from
/// their parent item, and the foreign key cascades on delete. That is why every
/// step route resolves the parent before doing anything — the parent is the only
/// place the partition is recorded.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Step {
    /// Service-generated identifier.
    pub id: StepId,
    /// The item this step belongs to.
    pub item_id: ItemId,
    /// Short instruction title.
    pub title: Title,
    /// Optional markdown body — the detail behind the title.
    pub body: Option<StepBody>,
    /// `pending` or `done`.
    pub status: Status,
    /// Sort position within the item. Serialised as `order`.
    pub sort_order: SortOrder,
    /// When the step was created.
    pub created_at: DateTime<Utc>,
    /// When any field of the step last changed.
    pub updated_at: DateTime<Utc>,
}
