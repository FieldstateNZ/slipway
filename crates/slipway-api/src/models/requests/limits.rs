//! Bounds on how much one request may carry.

/// Most steps one request may create, whether inline on `POST /v1/items` or
/// appended by `POST /v1/items/{id}/steps`.
///
/// A walkthrough of 500 instructions is already past the point of being usable;
/// the bound is here so a runaway generator cannot turn one call into an
/// unbounded transaction.
pub const MAX_STEPS_PER_REQUEST: usize = 500;

/// Most ids one reorder may name.
///
/// A reorder renumbers its whole scope under a row lock, so the cost is bounded
/// by the size of the scope. This bound keeps a single request from holding that
/// lock for an unreasonable stretch.
pub const MAX_REORDER_IDS: usize = 5_000;
