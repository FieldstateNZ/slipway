//! A step, as returned.

use chrono::{DateTime, Utc};

use crate::models::item_id::ItemId;
use crate::models::status::Status;
use crate::models::step::Step;
use crate::models::step_id::StepId;

/// One instruction in an item's walkthrough.
#[derive(Debug, Clone, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct StepResponse {
    /// The step's identifier. Address it directly at `/v1/steps/{id}`.
    pub id: StepId,
    /// The item this step belongs to. A step never moves between items.
    pub item_id: ItemId,
    /// Short instruction title.
    #[schema(example = "Create the npm org")]
    pub title: String,
    /// Markdown body, or `null`. This is the detail behind the title — the
    /// commands to run, the caveats — and it is markdown, not plain text.
    pub body: Option<String>,
    /// `pending` or `done`.
    pub status: Status,
    /// Sort position within the item, ascending. Fractional values are normal:
    /// inserting between two steps takes the midpoint of their orders.
    #[schema(example = 2.0)]
    pub order: f64,
    /// When the step was created (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// When the step last changed (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

impl From<Step> for StepResponse {
    fn from(step: Step) -> Self {
        Self {
            id: step.id,
            item_id: step.item_id,
            title: step.title.into(),
            body: step.body.map(Into::into),
            status: step.status,
            order: step.sort_order.value(),
            created_at: step.created_at,
            updated_at: step.updated_at,
        }
    }
}
