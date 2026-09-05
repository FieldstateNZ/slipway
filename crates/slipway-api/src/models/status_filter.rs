//! The `status` query parameter on `GET /v1/items`.

use crate::models::status::Status;

/// Which statuses a list request wants back.
///
/// Distinct from [`Status`] because it has a third case — `all` — and because
/// its default is load-bearing: **omitting `status` returns only pending
/// items**. The list is a "what's next" surface, so finished work has to be
/// asked for explicitly or it would grow without bound and bury the top.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    serde::Deserialize,
    serde::Serialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum StatusFilter {
    /// Only outstanding items. The default.
    #[default]
    Pending,
    /// Only finished items.
    Done,
    /// Both, in order.
    All,
}

impl StatusFilter {
    /// The status to filter on, or `None` to mean "do not filter".
    ///
    /// Returning an `Option` rather than branching in SQL keeps the query
    /// single-shaped: one `WHERE ($n::slipway_status IS NULL OR status = $n)`
    /// clause covers all three cases.
    #[must_use]
    pub const fn as_status(self) -> Option<Status> {
        match self {
            Self::Pending => Some(Status::Pending),
            Self::Done => Some(Status::Done),
            Self::All => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_pending_so_done_items_stay_out_of_the_way() {
        assert_eq!(StatusFilter::default(), StatusFilter::Pending);
        assert_eq!(StatusFilter::default().as_status(), Some(Status::Pending));
    }

    #[test]
    fn all_filters_on_nothing() {
        assert_eq!(StatusFilter::All.as_status(), None);
    }
}
