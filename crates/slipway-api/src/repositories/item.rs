//! Queries against the `item` table.
//!
//! Split by what the queries do rather than by entity, because the item table is
//! read three different ways — plain rows, rows with step tallies, and rows under
//! a lock — and mixing those in one file made it hard to see which was which.
//!
//! Note that the three tally queries ([`read::list`], [`read::summary`],
//! [`read::next`]) each spell out the same counting join. sqlx 0.9 rejects
//! dynamically assembled SQL at compile time, which is a guard worth keeping, so
//! the join is repeated rather than shared through a `format!`. Any change to the
//! tallies has to be made in all three.

pub mod item_filter;
pub mod item_patch;
pub mod new_item;
pub mod order;
pub mod read;
pub mod write;

pub use item_filter::ItemFilter;
pub use item_patch::ItemPatch;
pub use new_item::NewItem;
