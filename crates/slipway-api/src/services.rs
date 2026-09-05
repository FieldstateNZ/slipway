//! One module per operation, each exposing a single `execute`.
//!
//! Operations are free functions taking `&PgPool`, not methods on service structs.
//! There is nothing else to inject — no per-domain configuration, no substitutable
//! collaborators — so a struct would exist only to hold a pool it immediately hands
//! to a query. A trait would be worse: the thing worth substituting in this service
//! is the SQL, and a fake repository proves you called a method, not that the
//! statement was right. The SQL is tested against a real Postgres instead.
//!
//! Where an operation needs several statements to agree, it opens a transaction and
//! passes `&mut *tx` down. Which operations those are, and why, is in
//! [`support::status_rules`] (the completion rules) and
//! [`crate::repositories`] (the locking order).

pub mod focus;
pub mod items;
pub mod steps;
pub mod support;
pub mod workspaces;
