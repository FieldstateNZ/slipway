//! The rules that keep an item's status honest about its steps.
//!
//! The invariant, stated once:
//!
//! > **A `done` item never has a pending step.**
//!
//! Note what that does *not* say. An item whose steps are all done may still be
//! `pending` — that is a reopened item, or one whose last pending step was
//! deleted. The implication runs one way only, and every rule here is a
//! consequence of it:
//!
//! | Event                            | Consequence                         |
//! |----------------------------------|-------------------------------------|
//! | last pending step completed      | item becomes `done`                 |
//! | item completed                   | all pending steps become `done`      |
//! | item reopened                    | steps untouched                     |
//! | a done item gains a pending step | item reopens                        |
//! | a done step is reopened          | item reopens                        |
//! | last pending step deleted        | **nothing** — item stays `pending`  |
//!
//! The last row is the one worth pausing on. Deleting a step is not doing it, so
//! there is nothing to conclude from it: an item whose remaining steps are all
//! done sits in exactly the same state as a reopened one, which the invariant
//! permits. Completing the item is still one call away, and whose call it is has
//! not changed.

use sqlx::PgConnection;

use crate::errors::ApiError;
use crate::models::item::Item;
use crate::models::status::Status;
use crate::repositories::item;
use crate::repositories::step;

/// Completes the item when the step just finished was its last pending one.
///
/// Call only after a step has been set `done`, and only while holding the item's
/// row lock — the pending count is read here and acted on immediately, which is a
/// check-then-write and races without the lock.
///
/// Returns the item as it now stands.
///
/// # Errors
///
/// A datastore failure.
pub async fn complete_item_if_last_step_done(
    connection: &mut PgConnection,
    current: &Item,
) -> Result<Item, ApiError> {
    if !current.status.is_pending() {
        return Ok(current.clone());
    }

    if step::read::count_pending(&mut *connection, current.id).await? > 0 {
        return Ok(current.clone());
    }

    Ok(item::write::set_status(&mut *connection, current.id, Status::Done).await?)
}

/// Reopens the item when it is `done` but now has a pending step.
///
/// Call after any change that can put a pending step under a finished item: a step
/// reopened by PATCH, or new steps appended. Repairs the invariant rather than
/// rejecting the write — a caller adding a step to a finished item is telling us
/// there is more to do, and the useful reading of that is "this item is not done
/// after all", not "409".
///
/// Returns the item as it now stands.
///
/// # Errors
///
/// A datastore failure.
pub async fn reopen_item_if_step_pending(
    connection: &mut PgConnection,
    current: &Item,
) -> Result<Item, ApiError> {
    if current.status.is_pending() {
        return Ok(current.clone());
    }

    if step::read::count_pending(&mut *connection, current.id).await? == 0 {
        return Ok(current.clone());
    }

    Ok(item::write::set_status(&mut *connection, current.id, Status::Pending).await?)
}
