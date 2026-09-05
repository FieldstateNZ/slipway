//! An item plus its step tallies, as returned by the list endpoint.

use crate::models::item::Item;

/// An item with its step counts, but without the steps themselves.
///
/// `GET /v1/items` returns these: a list caller wants to know that an item has
/// nine steps with two done, not to receive nine markdown bodies it will not
/// render. The counts are computed in SQL in the same query as the items, so
/// listing a workspace stays one round trip regardless of how many items it
/// holds.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ItemSummary {
    /// The item row.
    #[sqlx(flatten)]
    pub item: Item,
    /// How many steps the item has, in any status.
    pub step_count: i64,
    /// How many of those steps are `done`.
    pub steps_done: i64,
}
