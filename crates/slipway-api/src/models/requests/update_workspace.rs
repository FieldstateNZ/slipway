//! Body of `PATCH /v1/workspaces/{id}`.

use crate::models::requests::validate::Validate;
use crate::models::workspace_name::WorkspaceName;

/// Renames a workspace.
///
/// Only the name can change. The id is the partition key every item row points
/// at, so renaming it would either orphan those rows or require rewriting all of
/// them — either way it is a migration, not a PATCH.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateWorkspaceRequest {
    /// The new display name.
    #[schema(value_type = String, example = "Karo", max_length = 200)]
    pub name: WorkspaceName,
}

impl Validate for UpdateWorkspaceRequest {}
