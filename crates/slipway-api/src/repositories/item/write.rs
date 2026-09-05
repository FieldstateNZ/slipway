//! Item writes.

use sqlx::{Executor, Postgres};

use crate::models::item::Item;
use crate::models::item_id::ItemId;
use crate::models::project::Project;
use crate::models::status::Status;
use crate::models::subject::Subject;
use crate::models::title::Title;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item::item_patch::ItemPatch;
use crate::repositories::item::new_item::NewItem;

/// Inserts an item.
///
/// # Errors
///
/// A foreign-key violation when the workspace does not exist — callers check for
/// the workspace first, so reaching that means it was deleted mid-transaction —
/// or any other datastore failure.
pub async fn insert<'e, E>(executor: E, item: NewItem<'_>) -> Result<Item, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "INSERT INTO item (id, workspace_id, subject, project, title, sort_order)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, workspace_id, subject, project, title, status, sort_order,
                   created_at, updated_at",
    )
    .bind(item.id.as_uuid())
    .bind(item.workspace_id.as_str())
    .bind(item.subject.as_str())
    .bind(item.project.map(Project::as_str))
    .bind(item.title.as_str())
    .bind(item.sort_order.value())
    .fetch_one(executor)
    .await
}

/// Applies a partial update, or returns `None` when the item is not in this
/// workspace.
///
/// One statement rather than a read-modify-write, so a concurrent update cannot
/// slip between the two halves. `coalesce($n, column)` leaves a column alone when
/// its bind is `NULL`; `project` needs the `CASE` because `NULL` is a value it can
/// legitimately be set *to*, so absence has to be signalled by a separate flag.
///
/// # Errors
///
/// Any datastore failure.
pub async fn update<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
    patch: ItemPatch<'_>,
) -> Result<Option<Item>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "UPDATE item SET
             title      = coalesce($3::text, title),
             subject    = coalesce($4::text, subject),
             project    = CASE WHEN $5 THEN $6::text ELSE project END,
             status     = coalesce($7::slipway_status, status),
             sort_order = coalesce($8::double precision, sort_order),
             updated_at = now()
         WHERE workspace_id = $1 AND id = $2
         RETURNING id, workspace_id, subject, project, title, status, sort_order,
                   created_at, updated_at",
    )
    .bind(workspace.as_str())
    .bind(id.as_uuid())
    .bind(patch.title.map(Title::as_str))
    .bind(patch.subject.map(Subject::as_str))
    .bind(patch.project.is_some())
    .bind(patch.project.flatten().map(Project::as_str))
    .bind(patch.status)
    .bind(patch.sort_order.map(crate::models::SortOrder::value))
    .fetch_optional(executor)
    .await
}

/// Sets an item's status by id.
///
/// Not workspace-scoped, and deliberately so: the only callers are the completion
/// rules, which have already resolved the item inside the request's workspace and
/// are holding its row lock. Adding the workspace to this statement would suggest
/// the check happens here, when in fact it happened earlier and under a lock this
/// statement does not take.
///
/// # Errors
///
/// Any datastore failure.
pub async fn set_status<'e, E>(executor: E, id: ItemId, status: Status) -> Result<Item, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "UPDATE item SET status = $2, updated_at = now()
         WHERE id = $1
         RETURNING id, workspace_id, subject, project, title, status, sort_order,
                   created_at, updated_at",
    )
    .bind(id.as_uuid())
    .bind(status)
    .fetch_one(executor)
    .await
}

/// Deletes an item and, by cascade, its steps. Reports whether a row was removed.
///
/// # Errors
///
/// Any datastore failure.
pub async fn delete<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<bool, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let result = sqlx::query("DELETE FROM item WHERE workspace_id = $1 AND id = $2")
        .bind(workspace.as_str())
        .bind(id.as_uuid())
        .execute(executor)
        .await?;

    Ok(result.rows_affected() > 0)
}
