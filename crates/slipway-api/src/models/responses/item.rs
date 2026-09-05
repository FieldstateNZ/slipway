//! An item with its walkthrough inline.

use chrono::{DateTime, Utc};

use crate::models::item_detail::ItemDetail;
use crate::models::item_id::ItemId;
use crate::models::responses::step::StepResponse;
use crate::models::status::Status;

/// An item and every step under it.
///
/// Returned wherever a single item is the subject of the request: `GET`,
/// `POST`, `PATCH`, and `POST …/complete`. Steps are included whatever their
/// status — a walkthrough with its finished steps hidden would read as though
/// it began in the middle.
///
/// Carries the same `step_count` / `steps_done` tallies as
/// [`ItemSummaryResponse`](super::ItemSummaryResponse) even though `steps` is
/// present, so the two item shapes stay supersets of one another and a caller
/// can read the same fields either way.
#[derive(Debug, Clone, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct ItemResponse {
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
    /// How many steps the item has, in any status.
    #[schema(example = 9)]
    pub step_count: i64,
    /// How many of those steps are `done`.
    #[schema(example = 2)]
    pub steps_done: i64,
    /// The walkthrough, ordered by `order` ascending. Empty when the item has
    /// no steps.
    pub steps: Vec<StepResponse>,
    /// When the item was created (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// When the item last changed (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

impl From<ItemDetail> for ItemResponse {
    fn from(detail: ItemDetail) -> Self {
        let ItemDetail { item, steps } = detail;

        // The steps are in hand, so the tallies are counted rather than queried.
        // `try_from` instead of `as`: saturating is nonsense either way at this
        // size, but it cannot panic and cannot silently wrap negative.
        let step_count = i64::try_from(steps.len()).unwrap_or(i64::MAX);
        let steps_done = i64::try_from(
            steps
                .iter()
                .filter(|step| !step.status.is_pending())
                .count(),
        )
        .unwrap_or(i64::MAX);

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
            steps: steps.into_iter().map(StepResponse::from).collect(),
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}
