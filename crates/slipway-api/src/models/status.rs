//! The binary status carried by both items and steps.

/// Whether a thing is still outstanding or finished.
///
/// Binary on purpose: there is no `in_progress`. An item or step is either on
/// the list or off it, which is what makes "the next thing" answerable without
/// a policy about how long something may sit half-done.
///
/// Backed by the Postgres enum `slipway_status`, so an invalid status is
/// rejected by the database as well as by this type.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    sqlx::Type,
    utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "slipway_status", rename_all = "lowercase")]
pub enum Status {
    /// Outstanding — still on the list.
    Pending,
    /// Finished. Reachable again by setting the status back to `pending`.
    Done,
}

impl Status {
    /// Whether this status is [`Status::Pending`], for the many places that
    /// only care about the outstanding case.
    #[must_use]
    pub const fn is_pending(self) -> bool {
        matches!(self, Self::Pending)
    }
}
