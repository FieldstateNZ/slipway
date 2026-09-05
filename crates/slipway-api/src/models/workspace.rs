//! The workspace entity — one hard partition of the list.

use chrono::{DateTime, Utc};

use crate::models::workspace_id::WorkspaceId;
use crate::models::workspace_name::WorkspaceName;

/// A workspace row.
///
/// Workspaces are the only entity that is not itself workspace-scoped: they
/// *are* the scope. Deleting one cascades to every item in it and, through the
/// items, to every step.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct Workspace {
    /// The slug, and the primary key. Immutable once created.
    pub id: WorkspaceId,
    /// Display name. Free text, renameable.
    pub name: WorkspaceName,
    /// When the workspace was created.
    pub created_at: DateTime<Utc>,
    /// When the workspace was last renamed.
    pub updated_at: DateTime<Utc>,
}
