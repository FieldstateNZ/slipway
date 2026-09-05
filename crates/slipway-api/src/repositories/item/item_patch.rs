//! The values an item update may change.

use crate::models::project::Project;
use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::subject::Subject;
use crate::models::title::Title;

/// A partial update to an item.
///
/// `None` means "leave this column alone". `project` nests one level deeper
/// because it is nullable: `Some(None)` clears the label, `None` leaves it.
#[derive(Debug, Clone, Copy, Default)]
pub struct ItemPatch<'a> {
    /// New title.
    pub title: Option<&'a Title>,
    /// New subject.
    pub subject: Option<&'a Subject>,
    /// New project label, or `Some(None)` to clear it.
    #[allow(clippy::option_option)]
    pub project: Option<Option<&'a Project>>,
    /// New status.
    pub status: Option<Status>,
    /// New sort position.
    pub sort_order: Option<SortOrder>,
}

impl ItemPatch<'_> {
    /// Whether this patch would change nothing.
    ///
    /// The service checks this and skips the `UPDATE` entirely, so an empty
    /// PATCH body reads the item back unchanged instead of bumping `updated_at`
    /// to record that nothing happened.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.subject.is_none()
            && self.project.is_none()
            && self.status.is_none()
            && self.sort_order.is_none()
    }
}
