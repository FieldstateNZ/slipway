//! The item entity — one line on the "what's next" list.

use chrono::{DateTime, Utc};

use crate::models::item_id::ItemId;
use crate::models::project::Project;
use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::subject::Subject;
use crate::models::title::Title;
use crate::models::workspace_id::WorkspaceId;

/// An item row.
///
/// Note `sort_order`: the column is named `sort_order` because `ORDER` is a
/// reserved SQL word, while the JSON field is `order`. The rename is confined
/// to the database and the entity — the response models translate it back.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Item {
    /// Service-generated identifier.
    pub id: ItemId,
    /// The workspace this item lives in. Never crosses.
    pub workspace_id: WorkspaceId,
    /// The identity the item belongs to. Recorded, filterable, not enforced.
    pub subject: Subject,
    /// Optional free-text grouping label.
    pub project: Option<Project>,
    /// The one-line title.
    pub title: Title,
    /// `pending` or `done`.
    pub status: Status,
    /// Sort position within the workspace. Serialised as `order`.
    pub sort_order: SortOrder,
    /// When the item was created.
    pub created_at: DateTime<Utc>,
    /// When any field of the item last changed.
    pub updated_at: DateTime<Utc>,
}
