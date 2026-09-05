//! Assembling an item with its walkthrough.

use sqlx::{Executor, Postgres};

use crate::errors::ApiError;
use crate::models::item::Item;
use crate::models::item_detail::ItemDetail;
use crate::repositories::step;

/// Loads an item's steps and pairs them with it.
///
/// Takes the item by value rather than re-reading it, because every caller has
/// just read or written it and a second read would only introduce the chance of
/// disagreeing with itself.
///
/// # Errors
///
/// A datastore failure.
pub async fn with_steps<'e, E>(executor: E, item: Item) -> Result<ItemDetail, ApiError>
where
    E: Executor<'e, Database = Postgres>,
{
    let steps = step::read::list_for_item(executor, item.id).await?;

    Ok(ItemDetail { item, steps })
}
