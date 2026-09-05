//! What to do next.

use sqlx::PgPool;

use crate::errors::ApiError;
use crate::models::item_summary::ItemSummary;
use crate::models::requests::next_query::NextQuery;
use crate::models::step::Step;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;
use crate::repositories::step;
use crate::services::support::workspace_guard::ensure_workspace;

/// The next thing to do, or nothing.
#[derive(Debug)]
pub struct Focus {
    /// The lowest-ordered pending item, or `None` when the list is clear.
    pub item: Option<ItemSummary>,
    /// That item's first pending step, or `None` when it has none.
    pub next_step: Option<Step>,
}

/// Reads the lowest-ordered pending item and its first pending step.
///
/// Both `None` means the filtered list is clear. An item with no `next_step` is a
/// normal answer, not a contradiction: it is a bare line to do with no walkthrough
/// under it.
///
/// # Errors
///
/// [`ApiError::UnknownWorkspace`] or a datastore failure.
pub async fn execute(
    pool: &PgPool,
    workspace: &WorkspaceId,
    query: &NextQuery,
) -> Result<Focus, ApiError> {
    ensure_workspace(pool, workspace).await?;

    let item = item::read::next(
        pool,
        workspace,
        query.project.as_ref(),
        query.subject.as_ref(),
    )
    .await?;

    // Two reads rather than one transaction. A completion landing between them can
    // only turn `next_step` into `None`, which leaves a perfectly coherent answer —
    // an item with nothing pending under it — so serialising a read-only pair of
    // queries would buy nothing.
    let next_step = match item.as_ref() {
        Some(summary) => step::read::first_pending(pool, summary.item.id).await?,
        None => None,
    };

    Ok(Focus { item, next_step })
}
