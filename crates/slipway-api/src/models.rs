//! Domain entities, the value newtypes they are built from, and the request /
//! response models at the HTTP edge.
//!
//! The split to know:
//!
//! * **Value newtypes** ([`Title`], [`Subject`], [`WorkspaceId`], …) can only
//!   be constructed through a checked `parse`, so anything holding one is
//!   holding a validated value. Validation therefore happens once, at the
//!   edge, instead of being re-checked defensively in every layer.
//! * **Entities** ([`Item`], [`Step`], [`Workspace`]) are database rows, built
//!   from those newtypes.
//! * **Requests and responses** are the wire format. They convert to and from
//!   entities through `From`/`TryFrom` impls that live beside the type being
//!   produced — there is no `mappers/` folder, because Rust's coherence rules
//!   already say where a conversion has to go.

mod bounded_text;

pub mod item;
pub mod item_detail;
pub mod item_id;
pub mod item_summary;
pub mod project;
pub mod requests;
pub mod responses;
pub mod sort_order;
pub mod status;
pub mod status_filter;
pub mod step;
pub mod step_body;
pub mod step_id;
pub mod subject;
pub mod title;
pub mod value_error;
pub mod workspace;
pub mod workspace_id;
pub mod workspace_name;

pub use item::Item;
pub use item_detail::ItemDetail;
pub use item_id::ItemId;
pub use item_summary::ItemSummary;
pub use project::Project;
pub use sort_order::SortOrder;
pub use status::Status;
pub use status_filter::StatusFilter;
pub use step::Step;
pub use step_body::StepBody;
pub use step_id::StepId;
pub use subject::Subject;
pub use title::Title;
pub use value_error::ValueError;
pub use workspace::Workspace;
pub use workspace_id::WorkspaceId;
pub use workspace_name::WorkspaceName;
