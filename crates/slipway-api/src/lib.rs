//! Slipway's REST API: workspaces, items, and the step walkthroughs under them,
//! over Postgres.
//!
//! # What this service is
//!
//! A plain REST surface. There is no authentication, no authorization, and no
//! MCP: AI write access is provided by a generic gateway that sits in front of
//! this API and reads [`GET /v1/openapi.json`](openapi) to learn what it can do.
//! That constraint is why the OpenAPI document is treated as a deliverable
//! rather than a by-product — every operation carries a stable `operationId`, a
//! summary, and a description written for a machine caller.
//!
//! # The shape of the code
//!
//! ```text
//! models/       entities, value newtypes, request + response types
//! repositories/ executor-generic SQL, one module per table
//! services/     the transactional rules
//! handlers/     one file per operation: extract, delegate, convert
//! extract/      workspace scoping and envelope-shaped rejections
//! routes.rs     every path this service serves, in one place
//! openapi.rs    the generated document
//! ```
//!
//! Repository functions are generic over the executor rather than boxed behind a
//! trait, which is what lets a service compose several of them inside one
//! transaction — see [`repositories`] for why that is load-bearing here and not
//! merely tidy.

pub mod config;
pub mod envelope;
pub mod errors;
pub mod extract;
pub mod handlers;
pub mod logging;
pub mod models;
pub mod openapi;
pub mod registration;
pub mod repositories;
pub mod routes;
pub mod services;

pub use config::ApiConfig;
pub use envelope::Data;
pub use errors::{ApiError, ErrorCode};
pub use registration::{build_api, ApiState};
