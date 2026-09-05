//! Step reads.

use sqlx::{Executor, Postgres};

use crate::models::item_id::ItemId;
use crate::models::step::Step;
use crate::models::step_id::StepId;

/// Every step of an item, in walkthrough order.
///
/// # Errors
///
/// Any datastore failure.
pub async fn list_for_item<'e, E>(executor: E, item_id: ItemId) -> Result<Vec<Step>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT id, item_id, title, body, status, sort_order, created_at, updated_at
         FROM step
         WHERE item_id = $1
         ORDER BY sort_order ASC, created_at ASC, id ASC",
    )
    .bind(item_id.as_uuid())
    .fetch_all(executor)
    .await
}

/// Reads one step by id, with no workspace check — see the module docs.
///
/// # Errors
///
/// Any datastore failure.
pub async fn find<'e, E>(executor: E, id: StepId) -> Result<Option<Step>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT id, item_id, title, body, status, sort_order, created_at, updated_at
         FROM step
         WHERE id = $1",
    )
    .bind(id.as_uuid())
    .fetch_optional(executor)
    .await
}

/// How many of an item's steps are still pending.
///
/// The question behind auto-completion. Only meaningful while the parent item's
/// row is locked: read it without the lock and a concurrent completion can change
/// the answer between the count and the decision made from it.
///
/// # Errors
///
/// Any datastore failure.
pub async fn count_pending<'e, E>(executor: E, item_id: ItemId) -> Result<i64, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_scalar("SELECT count(*) FROM step WHERE item_id = $1 AND status = 'pending'")
        .bind(item_id.as_uuid())
        .fetch_one(executor)
        .await
}

/// The lowest-ordered pending step of an item, or `None` when none is left.
///
/// Backs both the `next_step` field on the completion responses and the step half
/// of `GET /v1/next`.
///
/// # Errors
///
/// Any datastore failure.
pub async fn first_pending<'e, E>(executor: E, item_id: ItemId) -> Result<Option<Step>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "SELECT id, item_id, title, body, status, sort_order, created_at, updated_at
         FROM step
         WHERE item_id = $1 AND status = 'pending'
         ORDER BY sort_order ASC, created_at ASC, id ASC
         LIMIT 1",
    )
    .bind(item_id.as_uuid())
    .fetch_optional(executor)
    .await
}
