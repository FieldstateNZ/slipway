//! Body of `POST /v1/workspaces`.

use crate::models::requests::validate::Validate;
use crate::models::workspace_id::WorkspaceId;
use crate::models::workspace_name::WorkspaceName;

/// Creates a workspace.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateWorkspaceRequest {
    /// The slug to create, e.g. `karo`. Chosen by the caller, not generated:
    /// it is the value that will travel in `X-Slipway-Workspace` on every item
    /// request, so it needs to be memorable. Immutable once created.
    #[schema(value_type = String, example = "karo", pattern = "^[a-z0-9][a-z0-9_-]{0,63}$")]
    pub id: WorkspaceId,
    /// Display name, e.g. `Karo Data Management`.
    #[schema(value_type = String, example = "Karo Data Management", max_length = 200)]
    pub name: WorkspaceName,
}

impl Validate for CreateWorkspaceRequest {}
