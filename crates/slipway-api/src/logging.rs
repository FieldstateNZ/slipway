//! Structured logging: stable event names, and numeric ids that mean the same thing
//! across every Fieldstate service.
//!
//! Two rules. Every entry carries an `event` name and an `event_id`, so a log query
//! can be written against a stable key rather than against prose that will be
//! reworded. And emission is wrapped in a function per event, so a field cannot be
//! spelled `workspace_id` in one call site and `workspace` in the next.

use crate::models::item_id::ItemId;
use crate::models::step_id::StepId;
use crate::models::workspace_id::WorkspaceId;

/// Event categories. Each occupies a range of 100 within a domain's id space.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum EventType {
    /// The operation did what it was asked.
    Success = 0,
    /// Input failed validation.
    Validation = 1,
    /// The operation failed and needs attention.
    Error = 2,
    /// A recoverable problem.
    Warning = 3,
    /// Development-time internal state.
    Debug = 4,
    /// Granular diagnostic detail.
    Trace = 5,
}

/// This service's domain id.
const DOMAIN: u32 = 1;

/// Builds an event id from domain, category, and number.
///
/// Format: `(domain * 1000) + (category * 100) + number`. So domain 1, `Success`,
/// event 3 is `1003`, and every id in `1000..1100` is a success in this domain.
#[must_use]
pub const fn event_id(domain: u32, event_type: EventType, number: u32) -> u32 {
    domain * 1000 + event_type as u32 * 100 + number
}

/// A workspace was created.
pub const WORKSPACE_CREATED: u32 = event_id(DOMAIN, EventType::Success, 1);
/// A workspace was deleted, along with everything in it.
pub const WORKSPACE_DELETED: u32 = event_id(DOMAIN, EventType::Success, 2);
/// An item was created.
pub const ITEM_CREATED: u32 = event_id(DOMAIN, EventType::Success, 3);
/// An item was completed.
pub const ITEM_COMPLETED: u32 = event_id(DOMAIN, EventType::Success, 4);
/// An item was deleted, along with its steps.
pub const ITEM_DELETED: u32 = event_id(DOMAIN, EventType::Success, 5);
/// A workspace's items were renumbered.
pub const ITEMS_REORDERED: u32 = event_id(DOMAIN, EventType::Success, 6);
/// A step was completed.
pub const STEP_COMPLETED: u32 = event_id(DOMAIN, EventType::Success, 7);
/// Steps were appended to an item.
pub const STEPS_APPENDED: u32 = event_id(DOMAIN, EventType::Success, 8);
/// A finished item was reopened by the status rules.
pub const ITEM_REOPENED: u32 = event_id(DOMAIN, EventType::Success, 9);

/// Records a workspace creation.
pub fn workspace_created(workspace: &WorkspaceId) {
    tracing::info!(
        event = "workspace.created",
        event_id = WORKSPACE_CREATED,
        workspace_id = %workspace,
        "workspace created"
    );
}

/// Records a workspace deletion. Logged at `warn`: it cascades to every item and
/// step in the workspace and cannot be undone through this API, so it is the one
/// routine operation worth finding without knowing to look for it.
pub fn workspace_deleted(workspace: &WorkspaceId) {
    tracing::warn!(
        event = "workspace.deleted",
        event_id = WORKSPACE_DELETED,
        workspace_id = %workspace,
        "workspace deleted, cascading to its items and steps"
    );
}

/// Records an item creation, and how much walkthrough came with it.
pub fn item_created(workspace: &WorkspaceId, item: ItemId, step_count: usize) {
    tracing::info!(
        event = "item.created",
        event_id = ITEM_CREATED,
        workspace_id = %workspace,
        item_id = %item,
        step_count,
        "item created"
    );
}

/// Records an item completion, and how long its walkthrough was.
pub fn item_completed(workspace: &WorkspaceId, item: ItemId, step_count: usize) {
    tracing::info!(
        event = "item.completed",
        event_id = ITEM_COMPLETED,
        workspace_id = %workspace,
        item_id = %item,
        step_count,
        "item completed, with every step under it"
    );
}

/// Records an item deletion.
pub fn item_deleted(workspace: &WorkspaceId, item: ItemId) {
    tracing::info!(
        event = "item.deleted",
        event_id = ITEM_DELETED,
        workspace_id = %workspace,
        item_id = %item,
        "item deleted, cascading to its steps"
    );
}

/// Records a reorder: how many ids the caller named, and how many rows were
/// renumbered as a result.
pub fn items_reordered(workspace: &WorkspaceId, named: usize, total: usize) {
    tracing::info!(
        event = "items.reordered",
        event_id = ITEMS_REORDERED,
        workspace_id = %workspace,
        named,
        total,
        "workspace items renumbered"
    );
}

/// Records a step completion, and whether it finished the item.
pub fn step_completed(workspace: &WorkspaceId, step: StepId, completed_item: bool) {
    tracing::info!(
        event = "step.completed",
        event_id = STEP_COMPLETED,
        workspace_id = %workspace,
        step_id = %step,
        completed_item,
        "step completed"
    );
}

/// Records steps being appended to an existing item.
pub fn steps_appended(workspace: &WorkspaceId, item: ItemId, count: usize) {
    tracing::info!(
        event = "steps.appended",
        event_id = STEPS_APPENDED,
        workspace_id = %workspace,
        item_id = %item,
        count,
        "steps appended"
    );
}

/// Records the status rules reopening a finished item.
///
/// Worth its own event because it is the one status change no caller asked for
/// directly: it happens because a pending step appeared under a `done` item.
pub fn item_reopened(item: ItemId, reason: &'static str) {
    tracing::info!(
        event = "item.reopened",
        event_id = ITEM_REOPENED,
        item_id = %item,
        reason,
        "item reopened to keep its status honest about its steps"
    );
}
