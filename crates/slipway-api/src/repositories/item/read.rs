//! Item reads.

use sqlx::{Executor, Postgres};

use crate::models::item::Item;
use crate::models::item_id::ItemId;
use crate::models::item_summary::ItemSummary;
use crate::models::project::Project;
use crate::models::subject::Subject;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item::item_filter::ItemFilter;

/// Reads one item, scoped to a workspace.
///
/// Scoped rather than keyed on id alone, so a caller holding an id from another
/// workspace gets `None` — indistinguishable from a deleted item, which is the
/// point. The partition does not leak through the 404.
///
/// # Errors
///
/// Any datastore failure.
pub async fn find<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<Option<Item>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT id, workspace_id, subject, project, title, status, sort_order, created_at, updated_at
         FROM item
         WHERE workspace_id = $1 AND id = $2",
    )
    .bind(workspace.as_str())
    .bind(id.as_uuid())
    .fetch_optional(executor)
    .await
}

/// Reads one item under a row lock, scoped to a workspace.
///
/// The gate for every rule that spans an item and its steps: hold this, then read
/// and write steps. Two concurrent completions of the same item's last two pending
/// steps both need to know whether they were last, and only one of them can be —
/// this lock is what makes them take turns rather than both deciding "not me".
///
/// # Errors
///
/// Any datastore failure.
pub async fn find_for_update<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<Option<Item>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT id, workspace_id, subject, project, title, status, sort_order, created_at, updated_at
         FROM item
         WHERE workspace_id = $1 AND id = $2
         FOR UPDATE",
    )
    .bind(workspace.as_str())
    .bind(id.as_uuid())
    .fetch_optional(executor)
    .await
}

/// Lists items with their step tallies, filtered and ordered.
///
/// The `LEFT JOIN LATERAL` counts each item's steps with one index scan per item
/// and returns both tallies from it, so the whole list is one round trip whatever
/// its length. An aggregate subquery always produces a row, so an item with no
/// steps comes back as `0, 0` rather than `NULL`.
///
/// # Errors
///
/// Any datastore failure.
pub async fn list<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    filter: ItemFilter<'_>,
) -> Result<Vec<ItemSummary>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT i.id, i.workspace_id, i.subject, i.project, i.title, i.status, i.sort_order,
                i.created_at, i.updated_at,
                tally.step_count, tally.steps_done
         FROM item i
         LEFT JOIN LATERAL (
             SELECT count(*) AS step_count,
                    count(*) FILTER (WHERE s.status = 'done') AS steps_done
             FROM step s
             WHERE s.item_id = i.id
         ) tally ON TRUE
         WHERE i.workspace_id = $1
           AND ($2::slipway_status IS NULL OR i.status = $2::slipway_status)
           AND ($3::text IS NULL OR i.project = $3::text)
           AND ($4::text IS NULL OR i.subject = $4::text)
         ORDER BY i.sort_order ASC, i.created_at ASC, i.id ASC",
    )
    .bind(workspace.as_str())
    .bind(filter.status)
    .bind(filter.project.map(Project::as_str))
    .bind(filter.subject.map(Subject::as_str))
    .fetch_all(executor)
    .await
}

/// Reads one item with its step tallies, scoped to a workspace.
///
/// # Errors
///
/// Any datastore failure.
pub async fn summary<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<Option<ItemSummary>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT i.id, i.workspace_id, i.subject, i.project, i.title, i.status, i.sort_order,
                i.created_at, i.updated_at,
                tally.step_count, tally.steps_done
         FROM item i
         LEFT JOIN LATERAL (
             SELECT count(*) AS step_count,
                    count(*) FILTER (WHERE s.status = 'done') AS steps_done
             FROM step s
             WHERE s.item_id = i.id
         ) tally ON TRUE
         WHERE i.workspace_id = $1 AND i.id = $2",
    )
    .bind(workspace.as_str())
    .bind(id.as_uuid())
    .fetch_optional(executor)
    .await
}

/// The lowest-ordered pending item in a workspace, with its step tallies.
///
/// Takes `project` and `subject` directly rather than an [`ItemFilter`], because the
/// status is hard-coded to `pending` here: this backs `GET /v1/next`, and "the next
/// thing to do" has no meaning for finished work. Accepting a filter with a `status`
/// field would invite a caller to set it and quietly have it ignored.
///
/// # Errors
///
/// Any datastore failure.
pub async fn next<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    project: Option<&Project>,
    subject: Option<&Subject>,
) -> Result<Option<ItemSummary>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT i.id, i.workspace_id, i.subject, i.project, i.title, i.status, i.sort_order,
                i.created_at, i.updated_at,
                tally.step_count, tally.steps_done
         FROM item i
         LEFT JOIN LATERAL (
             SELECT count(*) AS step_count,
                    count(*) FILTER (WHERE s.status = 'done') AS steps_done
             FROM step s
             WHERE s.item_id = i.id
         ) tally ON TRUE
         WHERE i.workspace_id = $1
           AND i.status = 'pending'
           AND ($2::text IS NULL OR i.project = $2::text)
           AND ($3::text IS NULL OR i.subject = $3::text)
         ORDER BY i.sort_order ASC, i.created_at ASC, i.id ASC
         LIMIT 1",
    )
    .bind(workspace.as_str())
    .bind(project.map(Project::as_str))
    .bind(subject.map(Subject::as_str))
    .fetch_optional(executor)
    .await
}
