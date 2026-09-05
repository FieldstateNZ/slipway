//! The wire format for everything the API accepts.
//!
//! Three conventions run through every type here:
//!
//! * **`deny_unknown_fields`.** A misspelled field is a `400`, not a silently
//!   ignored value. For a caller that cannot read the source — a gateway, or an
//!   AI behind one — a rejected typo is far cheaper than a write that appears to
//!   succeed while dropping half the payload.
//! * **Newtype fields.** Each field deserialises straight into its validated
//!   domain type, so a request that deserialises has already been checked.
//!   Rules that a single field's type cannot express (a list must be non-empty,
//!   its ids must be unique) live in [`Validate`], which the
//!   [`ApiJson`](crate::extract::api_json::ApiJson) extractor runs before the
//!   handler is entered.
//! * **An optional `workspace` field.** Every write body may carry one, and it
//!   takes precedence over the `X-Slipway-Workspace` header and the `?workspace`
//!   query parameter. The field is repeated on each type rather than flattened
//!   in from a shared struct, because `serde`'s `flatten` and
//!   `deny_unknown_fields` cannot be used together — and of the two,
//!   `deny_unknown_fields` is worth more.

pub mod create_item;
pub mod create_steps;
pub mod create_workspace;
pub mod limits;
pub mod list_items_query;
pub mod new_step;
pub mod next_query;
pub mod optional_field;
pub mod reorder_items;
pub mod reorder_steps;
pub mod update_item;
pub mod update_step;
pub mod update_workspace;
pub mod validate;
pub mod workspace_query;

pub use create_item::CreateItemRequest;
pub use create_steps::CreateStepsRequest;
pub use create_workspace::CreateWorkspaceRequest;
pub use list_items_query::ListItemsQuery;
pub use new_step::NewStep;
pub use next_query::NextQuery;
pub use reorder_items::ReorderItemsRequest;
pub use reorder_steps::ReorderStepsRequest;
pub use update_item::UpdateItemRequest;
pub use update_step::UpdateStepRequest;
pub use update_workspace::UpdateWorkspaceRequest;
pub use validate::Validate;
pub use workspace_query::WorkspaceQuery;
