//! What goes inside `data` for each operation.
//!
//! One cohesive concept — the per-operation payload shapes — kept together so
//! the whole response vocabulary of the API is readable in one screen. Each is
//! a named type rather than an anonymous object so the OpenAPI document gives
//! the gateway something to bind to.
//!
//! The keys are always nouns naming what came back (`item`, `steps`,
//! `next_step`), never a bare array at the top level. That leaves room to add a
//! field later without changing the shape of `data` itself.

use crate::models::responses::item::ItemResponse;
use crate::models::responses::item_summary::ItemSummaryResponse;
use crate::models::responses::step::StepResponse;
use crate::models::responses::workspace::WorkspaceResponse;

/// Payload of `GET /v1/workspaces`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct WorkspacesPayload {
    /// Every workspace, ordered by id.
    pub workspaces: Vec<WorkspaceResponse>,
}

/// Payload of the single-workspace operations.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct WorkspacePayload {
    /// The workspace that was created, read, or renamed.
    pub workspace: WorkspaceResponse,
}

/// Payload of `GET /v1/items` and `POST /v1/items/reorder`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct ItemsPayload {
    /// Items without their steps, ordered by `order` ascending.
    pub items: Vec<ItemSummaryResponse>,
}

/// Payload of every operation whose subject is one item.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct ItemPayload {
    /// The item, with its steps inline.
    pub item: ItemResponse,
}

/// Payload of `POST /v1/items/{id}/steps/reorder`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct StepsPayload {
    /// The item's steps, ordered by `order` ascending.
    pub steps: Vec<StepResponse>,
}

/// Payload of `POST /v1/items/{id}/steps`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct CreatedStepsPayload {
    /// The steps that were created, in the order they were supplied.
    pub steps: Vec<StepResponse>,
    /// The parent item as it now stands. Worth reading: appending a pending
    /// step to a `done` item reopens the item, and this is where that shows up.
    pub item: ItemSummaryResponse,
}

/// Payload of `PATCH /v1/steps/{id}`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct StepPayload {
    /// The step as it now stands.
    pub step: StepResponse,
    /// The parent item as it now stands — completing the last pending step
    /// completes the item, and reopening any step reopens it.
    pub item: ItemSummaryResponse,
}

/// Payload of `POST /v1/steps/{id}/complete`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct CompleteStepPayload {
    /// The step that was just completed.
    pub step: StepResponse,
    /// The next pending step in the same item, or `null` when there is none
    /// left — which is also the case in which `item.status` has become `done`.
    pub next_step: Option<StepResponse>,
    /// The parent item as it now stands.
    pub item: ItemSummaryResponse,
}

/// Payload of `GET /v1/next`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct NextPayload {
    /// The lowest-ordered pending item, or `null` when the list is clear.
    pub item: Option<ItemSummaryResponse>,
    /// That item's first pending step, or `null` when the item has no steps
    /// (or there is no item). An item can be present with no next step: it is
    /// a bare line to do, with no walkthrough.
    pub next_step: Option<StepResponse>,
}
