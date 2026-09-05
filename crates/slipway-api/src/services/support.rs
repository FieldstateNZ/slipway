//! Pieces shared by more than one operation.
//!
//! Everything here is either a guard that must not be forgotten (does this
//! workspace exist, is this item in it, is this step's parent in it) or a rule
//! that has to read the same way from every direction (the completion rules, the
//! reorder rule). Each lives in exactly one place so that "did we check that?" has
//! a single answer.
//!
//! The multi-statement helpers take `&mut PgConnection` rather than being generic
//! over the executor. They have to: each runs several statements that only mean
//! something together, and a generic `E: Executor` is consumed by the first one.

pub mod item_detail;
pub mod item_lookup;
pub mod reorder_plan;
pub mod status_rules;
pub mod step_lookup;
pub mod workspace_guard;
