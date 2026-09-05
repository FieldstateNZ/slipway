//! The values an item insert needs.

use crate::models::item_id::ItemId;
use crate::models::project::Project;
use crate::models::sort_order::SortOrder;
use crate::models::subject::Subject;
use crate::models::title::Title;
use crate::models::workspace_id::WorkspaceId;

/// An item about to be inserted.
///
/// Distinct from [`Item`](crate::models::Item) because the two hold different
/// things: an `Item` has `created_at` and `updated_at`, which only exist once the
/// database has assigned them. Passing an `Item` with invented timestamps to an
/// insert would be a lie the compiler could not catch.
///
/// Borrows rather than owns, so a create-with-steps can build one per row without
/// cloning the workspace id and subject for each.
#[derive(Debug, Clone, Copy)]
pub struct NewItem<'a> {
    /// The id the service minted for this item.
    pub id: ItemId,
    /// Workspace to create it in.
    pub workspace_id: &'a WorkspaceId,
    /// The identity it belongs to.
    pub subject: &'a Subject,
    /// Grouping label, if any.
    pub project: Option<&'a Project>,
    /// One-line title.
    pub title: &'a Title,
    /// Sort position within the workspace.
    pub sort_order: SortOrder,
}
