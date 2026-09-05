//! The wire format for everything the API returns.
//!
//! Response models use primitives (`String`, `f64`, `DateTime<Utc>`) rather
//! than the domain newtypes, for two reasons: the OpenAPI document then
//! describes each field inline with its own description instead of pointing at
//! a shared `$ref`, and the published shape stays free to differ from the
//! internal one. `sort_order` becoming `order` on the way out is exactly that
//! freedom being used.

pub mod item;
pub mod item_summary;
pub mod payloads;
pub mod step;
pub mod workspace;

pub use item::ItemResponse;
pub use item_summary::ItemSummaryResponse;
pub use step::StepResponse;
pub use workspace::WorkspaceResponse;
