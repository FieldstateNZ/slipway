//! SQL, one module per table.
//!
//! # Why these are executor-generic functions and not a boxed trait
//!
//! Every function here takes its executor as a parameter:
//!
//! ```ignore
//! pub async fn find_for_update<'e, E>(executor: E, id: ItemId) -> Result<Option<Item>, sqlx::Error>
//! where
//!     E: sqlx::Executor<'e, Database = sqlx::Postgres>,
//! ```
//!
//! That signature is load-bearing, not stylistic. An `Arc<dyn ItemRepository>`
//! holding a pool takes a fresh connection per call, so a `SELECT … FOR UPDATE`
//! followed by a conditional `UPDATE` would run on two different connections:
//! the row lock is taken and released on the first, and the update races on the
//! second. Every rule in this service is a check-then-write of exactly that
//! shape — "if this was the last pending step, complete the item" — so boxing
//! the repository would make those rules quietly wrong, and un-fixable without
//! changing the signature, because the transaction handle would have nowhere to
//! live.
//!
//! Taking the executor as a parameter means the same function runs against a
//! pool for a plain read, or against an open transaction when a rule needs
//! several statements to agree. Callers pass `&pool` or `&mut *tx`.
//!
//! # Locking order
//!
//! **The parent item row is the gate.** Any operation that mutates a step, or
//! reads a step's status to decide something, locks the item with `FOR UPDATE`
//! first and does everything else inside that lock. Steps are never locked
//! before their item. That single rule is what keeps two concurrent step
//! completions on the same item from both concluding they were not the last one.
//!
//! Ordering operations lock differently: they take a lock on the *scope* — the
//! workspace row for an item reorder or append, the item row for a step reorder
//! or append — because they read a maximum or renumber a whole list, and both
//! are wrong under a concurrent write. Rows locked in bulk are locked in `id`
//! order, which is stable across transactions, so two concurrent reorders of the
//! same scope queue instead of deadlocking.

pub mod item;
pub mod ordered_row;
pub mod step;
pub mod workspace_repository;
