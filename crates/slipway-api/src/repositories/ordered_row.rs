//! What a reorder reads before it renumbers.

use chrono::{DateTime, Utc};

use crate::models::sort_order::SortOrder;

/// One row of a scope's current ordering.
///
/// Generic over the id type so the item and step reorders share both this and
/// the planning function that consumes it
/// ([`plan_reorder`](crate::services::support::reorder_plan::plan_reorder)) —
/// the two reorders have identical semantics, and the only thing that differs
/// is which table they read.
///
/// `created_at` is carried because it is the tie-breaker: two rows can hold the
/// same `sort_order` (nothing stops a caller from patching a duplicate), and
/// a reorder has to be deterministic about which of them comes first.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedRow<Id> {
    /// The row's id.
    pub id: Id,
    /// Its current sort position.
    pub sort_order: SortOrder,
    /// When it was created — the tie-breaker for equal sort positions.
    pub created_at: DateTime<Utc>,
}
