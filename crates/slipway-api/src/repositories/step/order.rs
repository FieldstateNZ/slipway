//! Reading and rewriting step sort positions.

use chrono::{DateTime, Utc};
use sqlx::{Executor, Postgres};

use crate::models::item_id::ItemId;
use crate::models::sort_order::SortOrder;
use crate::models::step_id::StepId;
use crate::repositories::ordered_row::OrderedRow;

/// The highest sort position among an item's steps, or `None` when it has none.
///
/// Callers append at `max + 1` while holding the parent item's row lock.
///
/// # Errors
///
/// Any datastore failure.
pub async fn max_sort_order<'e, E>(
    executor: E,
    item_id: ItemId,
) -> Result<Option<SortOrder>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_scalar("SELECT max(sort_order) FROM step WHERE item_id = $1")
        .bind(item_id.as_uuid())
        .fetch_one(executor)
        .await
}

/// Locks every step of an item and returns their current ordering.
///
/// Locked in `id` order for the same reason as items: it is the one order every
/// transaction agrees on, so concurrent reorders queue rather than deadlock.
///
/// # Errors
///
/// Any datastore failure.
pub async fn lock_ordering<'e, E>(
    executor: E,
    item_id: ItemId,
) -> Result<Vec<OrderedRow<StepId>>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<(StepId, SortOrder, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, sort_order, created_at
         FROM step
         WHERE item_id = $1
         ORDER BY id ASC
         FOR UPDATE",
    )
    .bind(item_id.as_uuid())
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

/// Writes a batch of new sort positions in one statement, skipping rows whose
/// position is unchanged.
///
/// # Errors
///
/// Any datastore failure.
pub async fn apply_orders<'e, E>(
    executor: E,
    orders: &[(StepId, SortOrder)],
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let ids: Vec<uuid::Uuid> = orders.iter().map(|(id, _)| id.as_uuid()).collect();
    let positions: Vec<f64> = orders.iter().map(|(_, order)| order.value()).collect();

    sqlx::query(
        "UPDATE step SET sort_order = new.sort_order, updated_at = now()
         FROM unnest($1::uuid[], $2::double precision[]) AS new(id, sort_order)
         WHERE step.id = new.id
           AND step.sort_order IS DISTINCT FROM new.sort_order",
    )
    .bind(&ids)
    .bind(&positions)
    .execute(executor)
    .await?;

    Ok(())
}
