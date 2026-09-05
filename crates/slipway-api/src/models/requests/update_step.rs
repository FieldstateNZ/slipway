//! Body of `PATCH /v1/steps/{id}`.

use crate::models::requests::optional_field::deserialize_present;
use crate::models::requests::validate::Validate;
use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::step_body::StepBody;
use crate::models::title::Title;
use crate::models::workspace_id::WorkspaceId;

/// Updates any subset of a step's fields.
///
/// Absent fields are left alone; `body` can be cleared by sending `null`.
///
/// `status` is the field with consequences beyond the step. Setting it to `done`
/// runs the same auto-completion rule as `POST /v1/steps/{id}/complete`: if it
/// was the item's last pending step, the item is completed in the same
/// transaction. Setting it back to `pending` runs that rule in reverse — a `done`
/// item with a pending step would be a lie, so the item is reopened.
#[derive(Debug, Default, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateStepRequest {
    /// Workspace the step's parent item is expected to be in. Overrides the
    /// header and query parameter.
    #[schema(value_type = Option<String>, example = "fieldstate")]
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    /// New title.
    #[schema(value_type = Option<String>, max_length = 500)]
    #[serde(default)]
    pub title: Option<Title>,
    /// New markdown body, or `null` to remove it.
    // The nesting carries the three-way instruction (absent / null / value)
    // that a PATCH needs; see `deserialize_present`.
    #[allow(clippy::option_option)]
    #[schema(value_type = Option<String>, max_length = 50000)]
    #[serde(default, deserialize_with = "deserialize_present")]
    pub body: Option<Option<StepBody>>,
    /// New status. `done` may complete the parent item; `pending` may reopen it.
    #[serde(default)]
    pub status: Option<Status>,
    /// New sort position within the item.
    #[schema(value_type = Option<f64>)]
    #[serde(default)]
    pub order: Option<SortOrder>,
}

impl Validate for UpdateStepRequest {}
