//! Queries against the `workspace` table.

use sqlx::{Executor, Postgres};

use crate::models::workspace::Workspace;
use crate::models::workspace_id::WorkspaceId;
use crate::models::workspace_name::WorkspaceName;

/// Lists every workspace, ordered by id.
///
/// Ordered by id rather than creation time because the id is what a caller
/// types: a stable alphabetical list is easier to scan than one whose order
/// depends on when each workspace happened to be made.
///
/// # Errors
///
/// Any datastore failure.
pub async fn list<'e, E>(executor: E) -> Result<Vec<Workspace>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as("SELECT id, name, created_at, updated_at FROM workspace ORDER BY id ASC")
        .fetch_all(executor)
        .await
}

/// Inserts a workspace.
///
/// # Errors
///
/// A unique violation when the id is taken — the caller maps that to
/// [`ApiError::WorkspaceExists`](crate::errors::ApiError::WorkspaceExists) — or
/// any other datastore failure.
pub async fn insert<'e, E>(
    executor: E,
    id: &WorkspaceId,
    name: &WorkspaceName,
) -> Result<Workspace, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "INSERT INTO workspace (id, name)
         VALUES ($1, $2)
         RETURNING id, name, created_at, updated_at",
    )
    .bind(id.as_str())
    .bind(name.as_str())
    .fetch_one(executor)
    .await
}

/// Renames a workspace, or returns `None` when no such workspace exists.
///
/// # Errors
///
/// Any datastore failure.
pub async fn rename<'e, E>(
    executor: E,
    id: &WorkspaceId,
    name: &WorkspaceName,
) -> Result<Option<Workspace>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as(
        "UPDATE workspace
         SET name = $2, updated_at = now()
         WHERE id = $1
         RETURNING id, name, created_at, updated_at",
    )
    .bind(id.as_str())
    .bind(name.as_str())
    .fetch_optional(executor)
    .await
}

/// Deletes a workspace and, by cascade, every item and step in it. Reports
/// whether a row was actually removed.
///
/// # Errors
///
/// Any datastore failure.
pub async fn delete<'e, E>(executor: E, id: &WorkspaceId) -> Result<bool, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let result = sqlx::query("DELETE FROM workspace WHERE id = $1")
        .bind(id.as_str())
        .execute(executor)
        .await?;

    Ok(result.rows_affected() > 0)
}

/// Whether a workspace exists. The cheap check behind workspace scoping.
///
/// # Errors
///
/// Any datastore failure.
pub async fn exists<'e, E>(executor: E, id: &WorkspaceId) -> Result<bool, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM workspace WHERE id = $1)")
        .bind(id.as_str())
        .fetch_one(executor)
        .await
}

/// Takes a row lock on a workspace, reporting whether it exists.
///
/// Used by the operations that compute an append position or renumber the whole
/// list. Reading `max(sort_order)` and then inserting `max + 1` is a
/// check-then-write: without this lock, two concurrent creates read the same
/// maximum and both claim it. Holding the workspace row serialises exactly those
/// operations and nothing else — a plain title PATCH does not take it.
///
/// # Errors
///
/// Any datastore failure.
pub async fn lock<'e, E>(executor: E, id: &WorkspaceId) -> Result<bool, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let locked: Option<String> =
        sqlx::query_scalar("SELECT id FROM workspace WHERE id = $1 FOR UPDATE")
            .bind(id.as_str())
            .fetch_optional(executor)
            .await?;

    Ok(locked.is_some())
}
