//! A workspace, as returned.

use chrono::{DateTime, Utc};

use crate::models::workspace::Workspace;

/// A workspace.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct WorkspaceResponse {
    /// The workspace slug. This is the value to send in `X-Slipway-Workspace`
    /// on item and step requests. Immutable.
    #[schema(example = "fieldstate")]
    pub id: String,
    /// Display name.
    #[schema(example = "Fieldstate")]
    pub name: String,
    /// When the workspace was created (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// When the workspace was last renamed (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

impl From<Workspace> for WorkspaceResponse {
    fn from(workspace: Workspace) -> Self {
        Self {
            id: workspace.id.into(),
            name: workspace.name.into(),
            created_at: workspace.created_at,
            updated_at: workspace.updated_at,
        }
    }
}
