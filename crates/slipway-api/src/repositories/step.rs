//! Queries against the `step` table.
//!
//! Steps have no workspace column: they reach it through `item_id`. Nothing here
//! takes a workspace, and nothing here checks one — that is the caller's job, done
//! by resolving the parent item in the request's workspace first. Keeping the
//! check out of these queries means there is exactly one place it can be
//! forgotten, and it is a place with a name:
//! [`require_step`](crate::services::support::step_lookup::require_step).

pub mod new_step_row;
pub mod order;
pub mod read;
pub mod step_patch;
pub mod write;

pub use new_step_row::NewStepRow;
pub use step_patch::StepPatch;
