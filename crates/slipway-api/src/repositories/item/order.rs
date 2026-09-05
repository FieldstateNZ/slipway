//! Reading and rewriting item sort positions.

use chrono::{DateTime, Utc};
use sqlx::{Executor, Postgres};

use crate::models::item_id::ItemId;
use crate::models::sort_order::SortOrder;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::ordered_row::OrderedRow;

/// The highest sort position in a workspace, or `None` when it holds no items.
///
/// Callers append at `max + 1`, which is only correct while the workspace row is
/// locked — see [`workspace_repository::lock`](crate::repositories::workspace_repository::lock).
///
/// # Errors
///
/// Any datastore failure.
pub async fn max_sort_order<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
) -> Result<Option<SortOrder>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_scalar("SELECT max(sort_order) FROM item WHERE workspace_id = $1")
        .bind(workspace.as_str())
        .fetch_one(executor)
        .await
}

/// Locks every item in a workspace and returns their current ordering.
///
/// Locked in `id` order, not `sort_order` order. That looks arbitrary and is not:
/// `id` order is identical for every transaction, whereas `sort_order` order is
/// exactly what a concurrent reorder is in the middle of changing. Two reorders
/// of one workspace therefore queue behind each other instead of each holding half
/// the rows the other needs.
///
/// Sequencing is applied afterwards, in Rust, by the caller.
///
/// # Errors
///
/// Any datastore failure.
pub async fn lock_ordering<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
) -> Result<Vec<OrderedRow<ItemId>>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<(ItemId, SortOrder, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, sort_order, created_at
         FROM item
         WHERE workspace_id = $1
         ORDER BY id ASC
         FOR UPDATE",
    )
    .bind(workspace.as_str())
    .fetch_all(executor)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, sort_order, created_at)| OrderedRow {
            id,
            sort_order,
            created_at,
        })
        .collect())
}

/// Writes a batch of new sort positions in one statement.
///
/// Rows whose position is unchanged are skipped by the `IS DISTINCT FROM` clause,
/// so a reorder that moves two items does not stamp `updated_at` on the other
/// forty.
///
/// # Errors
///
/// Any datastore failure.
pub async fn apply_orders<'e, E>(
    executor: E,
    orders: &[(ItemId, SortOrder)],
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let ids: Vec<uuid::Uuid> = orders.iter().map(|(id, _)| id.as_uuid()).collect();
    let positions: Vec<f64> = orders.iter().map(|(_, order)| order.value()).collect();

    sqlx::query(
        "UPDATE item SET sort_order = new.sort_order, updated_at = now()
         FROM unnest($1::uuid[], $2::double precision[]) AS new(id, sort_order)
         WHERE item.id = new.id
           AND item.sort_order IS DISTINCT FROM new.sort_order",
    )
    .bind(&ids)
    .bind(&positions)
    .execute(executor)
    .await?;

    Ok(())
}
