//! Step writes.

use sqlx::{Executor, Postgres};

use crate::models::item_id::ItemId;
use crate::models::sort_order::SortOrder;
use crate::models::status::Status;
use crate::models::step::Step;
use crate::models::step_body::StepBody;
use crate::models::step_id::StepId;
use crate::models::title::Title;
use crate::repositories::step::new_step_row::NewStepRow;
use crate::repositories::step::step_patch::StepPatch;

/// Inserts a batch of steps in one statement and returns them in walkthrough
/// order.
///
/// One statement rather than a loop: a 200-step walkthrough would otherwise be 200
/// round trips inside one transaction, holding the parent item's lock for all of
/// them. The columns arrive as parallel arrays and `unnest` zips them back into
/// rows.
///
/// `RETURNING` makes no promise about row order, so the result is sorted before it
/// is handed back — the caller supplied these steps as an ordered list and expects
/// them back the same way.
///
/// # Errors
///
/// Any datastore failure.
pub async fn insert_many<'e, E>(
    executor: E,
    item_id: ItemId,
    steps: &[NewStepRow<'_>],
) -> Result<Vec<Step>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let ids: Vec<uuid::Uuid> = steps.iter().map(|step| step.id.as_uuid()).collect();
    let titles: Vec<&str> = steps.iter().map(|step| step.title.as_str()).collect();
    let bodies: Vec<Option<&str>> = steps
        .iter()
        .map(|step| step.body.map(StepBody::as_str))
        .collect();
    let positions: Vec<f64> = steps.iter().map(|step| step.sort_order.value()).collect();

    let mut inserted: Vec<Step> = sqlx::query_as(
        "INSERT INTO step (id, item_id, title, body, sort_order)
         SELECT new.id, $1, new.title, new.body, new.sort_order
         FROM unnest($2::uuid[], $3::text[], $4::text[], $5::double precision[])
              AS new(id, title, body, sort_order)
         RETURNING id, item_id, title, body, status, sort_order, created_at, updated_at",
    )
    .bind(item_id.as_uuid())
    .bind(&ids)
    .bind(&titles)
    .bind(&bodies)
    .bind(&positions)
    .fetch_all(executor)
    .await?;

    inserted.sort_by(|left, right| {
        left.sort_order
            .value()
            .total_cmp(&right.sort_order.value())
            .then_with(|| left.id.cmp(&right.id))
    });

    Ok(inserted)
}

/// Applies a partial update to a step, or returns `None` when no such step exists.
///
/// # Errors
///
/// Any datastore failure.
pub async fn update<'e, E>(
    executor: E,
    id: StepId,
    patch: StepPatch<'_>,
) -> Result<Option<Step>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "UPDATE step SET
             title      = coalesce($2::text, title),
             body       = CASE WHEN $3 THEN $4::text ELSE body END,
             status     = coalesce($5::slipway_status, status),
             sort_order = coalesce($6::double precision, sort_order),
             updated_at = now()
         WHERE id = $1
         RETURNING id, item_id, title, body, status, sort_order, created_at, updated_at",
    )
    .bind(id.as_uuid())
    .bind(patch.title.map(Title::as_str))
    .bind(patch.body.is_some())
    .bind(patch.body.flatten().map(StepBody::as_str))
    .bind(patch.status)
    .bind(patch.sort_order.map(SortOrder::value))
    .fetch_optional(executor)
    .await
}

/// Marks every pending step of an item `done`, and reports how many changed.
///
/// The downward half of the completion rules: completing an item completes its
/// walkthrough. Already-done steps are left untouched, so their `updated_at`
/// keeps saying when they were actually finished.
///
/// # Errors
///
/// Any datastore failure.
pub async fn complete_all_pending<'e, E>(executor: E, item_id: ItemId) -> Result<u64, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let result = sqlx::query(
        "UPDATE step SET status = 'done', updated_at = now()
         WHERE item_id = $1 AND status = 'pending'",
    )
    .bind(item_id.as_uuid())
    .execute(executor)
    .await?;

    Ok(result.rows_affected())
}

/// Sets one step's status.
///
/// # Errors
///
/// Any datastore failure.
pub async fn set_status<'e, E>(executor: E, id: StepId, status: Status) -> Result<Step, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "UPDATE step SET status = $2, updated_at = now()
         WHERE id = $1
         RETURNING id, item_id, title, body, status, sort_order, created_at, updated_at",
    )
    .bind(id.as_uuid())
    .bind(status)
    .fetch_one(executor)
    .await
}

/// Deletes a step. Reports whether a row was removed.
///
/// # Errors
///
/// Any datastore failure.
pub async fn delete<'e, E>(executor: E, id: StepId) -> Result<bool, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let result = sqlx::query("DELETE FROM step WHERE id = $1")
        .bind(id.as_uuid())
        .execute(executor)
        .await?;

    Ok(result.rows_affected() > 0)
}
