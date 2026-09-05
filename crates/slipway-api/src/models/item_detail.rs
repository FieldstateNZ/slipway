//! An item together with its full walkthrough.

use crate::models::item::Item;
use crate::models::step::Step;

/// An item and every step under it, in order.
///
/// Returned by `GET /v1/items/{id}`, `POST /v1/items`, and the completion
/// endpoints. Steps are included whatever their status — a walkthrough with the
/// finished steps hidden would read as though it started in the middle.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDetail {
    /// The item row.
    pub item: Item,
    /// Its steps, ordered by `sort_order` ascending.
    pub steps: Vec<Step>,
}
