//! The step operations.
//!
//! Every one of these begins by resolving the step or item inside the request's
//! workspace and locking the parent item — see
//! [`require_step`](crate::services::support::step_lookup::require_step) and the
//! locking order in [`crate::repositories`]. Steps are addressed globally but are
//! never reachable across a workspace boundary.

pub mod complete_step;
pub mod create_steps;
pub mod delete_step;
pub mod reorder_steps;
pub mod update_step;
