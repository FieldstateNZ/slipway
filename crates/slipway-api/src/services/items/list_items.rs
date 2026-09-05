//! Lists a workspace's items.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_summary::ItemSummary;
use crate::models::requests::list_items_query::ListItemsQuery;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::item::item_filter::ItemFilter;
use crate::services::support::workspace_guard::ensure_workspace;

/// Reads the items of a workspace, filtered and ordered by position.
///
/// Steps are not included — only their tallies. A list of forty items would
/// otherwise carry a few hundred markdown bodies that the caller has not asked to
/// read.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`] when the workspace does not exist, or a datastore
/// failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    query: &ListItemsQuery,
) -> Result<Vec<ItemSummary>, ApiError> {
    ensure_workspace(pool, workspace).await?;

    let filter = ItemFilter {
        status: query.status.as_status(),
        project: query.project.as_ref(),
        subject: query.subject.as_ref(),
    };

    Ok(item::read::list(pool, workspace, filter).await?)
}
