//! Filters for the item reads.

use crate::models::project::Project;
use crate::models::status::Status;
use crate::models::subject::Subject;

/// Which items a read should return.
///
/// Every field is optional and means "do not filter on this" when absent. The
/// SQL binds them all unconditionally and tests each with
/// `($n IS NULL OR column = $n)`, so one query shape serves every combination —
/// no query assembly, and therefore no chance of assembling one wrongly.
#[derive(Debug, Clone, Copy, Default)]
pub struct ItemFilter<'a> {
    /// Restrict to one status, or `None` for every status.
    pub status: Option<Status>,
    /// Restrict to one project label.
    pub project: Option<&'a Project>,
    /// Restrict to one subject.
    pub subject: Option<&'a Subject>,
}
