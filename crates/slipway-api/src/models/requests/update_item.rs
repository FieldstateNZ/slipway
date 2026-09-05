//! Body of `PATCH /v1/items/{id}`.

use crate::models::project::Project;
use crate::models::requests::optional_field::deserialize_present;
use crate::models::requests::validate::Validate;
use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::subject::Subject;
use crate::models::title::Title;
use crate::models::workspace_id::WorkspaceId;

/// Updates any subset of an item's fields.
///
/// Absent fields are left alone. `project` is the one field that can also be
/// *cleared*, by sending it as `null` — see
/// [`crate::models::requests::optional_field::deserialize_present`]
/// for how absent and null are told apart.
///
/// Setting `status` here is equivalent to the completion endpoints and carries
/// the same consequences: `done` completes every pending step, `pending` reopens
/// the item and leaves its steps as they are.
#[derive(Debug, Default, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateItemRequest {
    /// Workspace the item is expected to be in. Overrides the header and query
    /// parameter. The item must already belong to this workspace — a PATCH
    /// cannot move an item between workspaces, because nothing crosses them.
    #[schema(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// New title.
    #[schema(value_type = Option<String>, max_length = 500)]
    #[serde(default)]
    pub title: Option<Title>,
    /// New project label, or `null` to remove the label entirely.
    // The nesting carries the three-way instruction (absent / null / value)
    // that a PATCH needs; see `deserialize_present`.
    #[allow(clippy::option_option)]
    #[schema(value_type = Option<String>, max_length = 200)]
    #[serde(default, deserialize_with = "deserialize_present")]
    pub project: Option<Option<Project>>,
    /// New status. `done` also completes every pending step of the item;
    /// `pending` reopens the item without touching its steps.
    #[serde(default)]
    pub status: Option<Status>,
    /// New sort position within the workspace. Append with `max + 1`, insert
    /// between two neighbours with their midpoint.
    #[schema(value_type = Option<f64>)]
    #[serde(default)]
    pub order: Option<SortOrder>,
    /// New subject — the identity the item belongs to.
    #[schema(value_type = Option<String>, max_length = 200)]
    #[serde(default)]
    pub subject: Option<Subject>,
}

impl Validate for UpdateItemRequest {}
