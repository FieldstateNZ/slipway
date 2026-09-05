//! One step in a create-steps payload.

use crate::models::step_body::StepBody;
use crate::models::title::Title;

/// A step to create.
///
/// Carries no `order` and no `status`: new steps are always `pending`, and their
/// order comes from their position in the array they arrived in. That is what
/// makes a walkthrough expressible as a plain list — the caller writes the steps
/// in the order they should be done, and nothing else needs saying.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewStep {
    /// Short instruction title, e.g. `Create the npm org`.
    #[schema(value_type = String, example = "Create the npm org", max_length = 500)]
    pub title: Title,
    /// Optional markdown body: the commands, the caveats, the detail behind the
    /// title. Send `null` or omit for a step whose title says everything.
    #[schema(value_type = Option<String>, example = "Run `npm org create fieldstate`.")]
    #[serde(default)]
    pub body: Option<StepBody>,
}
