//! The identifier of a step.

use uuid::Uuid;

/// A stable step identifier.
///
/// Steps are addressed globally (`PATCH /v1/steps/{id}`) even though they only
/// exist inside an item, so this id travels on its own. Every such route still
/// resolves the step's parent item and checks it against the request's workspace —
/// see [`require_step`](crate::services::support::step_lookup::require_step) —
/// because a global address must not become a way around the workspace partition.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    sqlx::Type,
    utoipa::ToSchema,
)]
#[serde(transparent)]
#[sqlx(transparent)]
#[schema(value_type = String, format = Uuid, example = "3b7d5f21-8e44-4c19-b2a6-0f5c8d3e7a92")]
pub struct StepId(Uuid);

impl StepId {
    /// Mints a fresh identifier.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// The underlying uuid, for SQL binds and log fields.
    #[must_use]
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for StepId {
    /// Equivalent to [`StepId::new`] — a fresh identifier, not a nil uuid.
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for StepId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}
