//! The values a step update may change.

use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::step_body::StepBody;
use crate::models::title::Title;

/// A partial update to a step.
///
/// `None` means "leave this column alone". `body` nests one level deeper because
/// it is nullable: `Some(None)` clears it, `None` leaves it.
#[derive(Debug, Clone, Copy, Default)]
pub struct StepPatch<'a> {
    /// New title.
    pub title: Option<&'a Title>,
    /// New markdown body, or `Some(None)` to clear it.
    #[allow(clippy::option_option)]
    pub body: Option<Option<&'a StepBody>>,
    /// New status.
    pub status: Option<Status>,
    /// New sort position.
    pub sort_order: Option<SortOrder>,
}

impl StepPatch<'_> {
    /// Whether this patch would change nothing, so the service can skip the
    /// `UPDATE` rather than stamp `updated_at` to record that nothing happened.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.body.is_none()
            && self.status.is_none()
            && self.sort_order.is_none()
    }
}
