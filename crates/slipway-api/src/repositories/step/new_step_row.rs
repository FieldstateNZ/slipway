//! The values a step insert needs.

use crate::models::sort_order::SortOrder;
use crate::models::step_body::StepBody;
use crate::models::step_id::StepId;
use crate::models::title::Title;

/// A step about to be inserted.
///
/// Carries no status: new steps are always `pending`, so the column is left to its
/// database default rather than being a value a caller could get wrong.
#[derive(Debug, Clone, Copy)]
pub struct NewStepRow<'a> {
    /// The id the service minted for this step.
    pub id: StepId,
    /// Short instruction title.
    pub title: &'a Title,
    /// Markdown detail, if any.
    pub body: Option<&'a StepBody>,
    /// Sort position within the item.
    pub sort_order: SortOrder,
}
