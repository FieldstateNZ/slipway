//! Extractors: they exist so that a handler which compiles has valid input, and so
//! that a rejected request looks like every other error this API returns.
//!
//! axum's own `Json`, `Query`, and `Path` reject with a plain-text body and their
//! own status choices. That would leave a caller parsing two different error
//! formats depending on whether the request failed before or after it reached a
//! handler — and the one it is most likely to hit while getting the payload right is
//! the one that would not be documented. The wrappers here delegate the parsing and
//! then re-dress the rejection as `{ "error": { "code", "message" } }`.
//!
//! Each wrapper also runs [`Validate`](crate::models::requests::Validate) after
//! deserialising, so whole-payload rules — non-empty lists, unique ids — are checked
//! before the handler body starts.

pub mod api_json;
pub mod api_path;
pub mod api_query;
pub mod workspace_header;
pub mod workspace_scope;

pub use api_json::ApiJson;
pub use api_path::ApiPath;
pub use api_query::ApiQuery;
pub use workspace_header::{WorkspaceHeader, WORKSPACE_HEADER};
