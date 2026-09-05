//! Resolving an item inside a workspace.

use sqlx::{Executor, Postgres};

use crate::errors::ApiError;
use crate::models::item::Item;
use crate::models::item_id::ItemId;
use crate::models::item_summary::ItemSummary;
use crate::models::workspace_id::WorkspaceId;
use crate::repositories::item;

/// Reads an item, failing with a 404 when it is not in this workspace.
///
/// "Not in this workspace" covers both "does not exist" and "exists somewhere
/// else", and the two are deliberately indistinguishable. If they were not, the
/// difference between the two 404s would be a way to enumerate other workspaces'
/// ids.
///
/// # Errors
///
/// [`ApiError::ItemNotFound`] or a datastore failure.
pub async fn require_item<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<Item, ApiError>
where
    E: Executor<'e, Database = Postgres>,
{
    item::read::find(executor, workspace, id)
        .await?
        .ok_or(ApiError::ItemNotFound(id))
}

/// Reads an item under a row lock, failing with a 404 when it is not in this
/// workspace.
///
/// The entry point for every operation that spans an item and its steps. Holding
/// this lock is what makes "was that the last pending step?" a question with one
/// answer.
///
/// # Errors
///
/// [`ApiError::ItemNotFound`] or a datastore failure.
pub async fn require_item_for_update<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<Item, ApiError>
where
    E: Executor<'e, Database = Postgres>,
{
    item::read::find_for_update(executor, workspace, id)
        .await?
        .ok_or(ApiError::ItemNotFound(id))
}

/// Reads an item with its step tallies, failing with a 404 when it is not in this
/// workspace.
///
/// Used to build the response after a step operation, so the tallies a caller sees
/// come from the database rather than from arithmetic done in the service.
///
/// # Errors
///
/// [`ApiError::ItemNotFound`] or a datastore failure.
pub async fn require_summary<'e, E>(
    executor: E,
    workspace: &WorkspaceId,
    id: ItemId,
) -> Result<ItemSummary, ApiError>
where
    E: Executor<'e, Database = Postgres>,
{
    item::read::summary(executor, workspace, id)
        .await?
        .ok_or(ApiError::ItemNotFound(id))
}
