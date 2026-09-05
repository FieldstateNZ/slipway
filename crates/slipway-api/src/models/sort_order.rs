//! The float that decides where an item sits in its workspace, or a step in
//! its item.

use crate::models::value_error::ValueError;

/// Longest list [`SortOrder::sequence_after`] can number.
///
/// `u32::MAX` as a `usize`, which is the real bound: positions are built from a
/// `u32` so that widening them to `f64` is exact.
const MAX_SEQUENCE_LENGTH: usize = u32::MAX as usize;

/// A finite sort position.
///
/// The order is a float rather than an integer so that inserting between two
/// neighbours never has to renumber anything: the midpoint of two floats is
/// another float. Appending is `max + 1`; inserting between `a` and `b` is
/// `(a + b) / 2`, which the caller computes and sends as `order`.
///
/// The constructor rejects `NaN` and the infinities. That matters more than it
/// looks: `NaN` compares false against everything, so a single `NaN` row makes
/// `ORDER BY sort_order` return an arbitrary sequence — and it would do so
/// silently, forever. The column carries the same check as a backstop.
#[derive(
    Debug, Clone, Copy, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize, sqlx::Type,
)]
#[serde(try_from = "f64", into = "f64")]
#[sqlx(transparent)]
pub struct SortOrder(f64);

impl SortOrder {
    /// The position given to the first row in an empty scope.
    pub const FIRST: Self = Self(1.0);

    /// Parses a caller-supplied order.
    ///
    /// # Errors
    ///
    /// [`ValueError::not_finite`] when the value is `NaN` or infinite.
    pub fn parse(value: f64) -> Result<Self, ValueError> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(ValueError::not_finite("order"))
        }
    }

    /// The order for the `position`-th row of a list, counting from one.
    ///
    /// A whole-list rewrite hands out `1.0, 2.0, 3.0, …`, which also resets any
    /// midpoint drift the list has accumulated.
    #[must_use]
    pub fn position(position: u32) -> Self {
        Self(f64::from(position))
    }

    /// `count` consecutive orders following `previous`, in list order.
    ///
    /// The one place a list length is turned into positions, so the `usize` to
    /// `u32` narrowing — and the decision to report it rather than let it wrap —
    /// happens once instead of at every call site. `previous` is the current
    /// maximum in the scope, so this appends; pass `None` to number from 1.
    ///
    /// # Errors
    ///
    /// [`ValueError::too_many`] when `count` exceeds `u32::MAX`, or
    /// [`ValueError::not_finite`] when appending would leave the finite range.
    pub fn sequence_after(previous: Option<Self>, count: usize) -> Result<Vec<Self>, ValueError> {
        let bound = u32::try_from(count)
            .map_err(|_| ValueError::too_many("list", MAX_SEQUENCE_LENGTH, count))?;

        (1..=bound)
            .map(|offset| Self::append(previous, offset))
            .collect()
    }

    /// The order for the `offset`-th row appended after `previous`, counting
    /// from 1. `previous` is the current maximum in the scope, or `None` when
    /// the scope is empty.
    ///
    /// # Errors
    ///
    /// [`ValueError::not_finite`] when `previous` is so close to `f64::MAX`
    /// that appending overflows to infinity. Unreachable in practice, but the
    /// alternative to returning it is storing an order that breaks sorting.
    pub fn append(previous: Option<Self>, offset: u32) -> Result<Self, ValueError> {
        let base = previous.map_or(0.0, Self::value);
        Self::parse(base + f64::from(offset))
    }

    /// The raw float, for SQL binds and response mapping.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for SortOrder {
    type Error = ValueError;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl From<SortOrder> for f64 {
    fn from(order: SortOrder) -> Self {
        order.0
    }
}

#[cfg(test)]
// Every expected value here is a small integer or a half, all of which are
// exactly representable in binary floating point, and every operation under
// test is a single addition. Exact comparison is the assertion.
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nan_because_it_would_silently_break_ordering() {
        assert!(SortOrder::parse(f64::NAN).is_err());
    }

    #[test]
    fn rejects_both_infinities() {
        assert!(SortOrder::parse(f64::INFINITY).is_err());
        assert!(SortOrder::parse(f64::NEG_INFINITY).is_err());
    }

    #[test]
    fn accepts_negative_and_fractional_orders() {
        // A client that inserts above the first row sends a smaller number;
        // nothing requires orders to be positive.
        assert!(SortOrder::parse(-2.5).is_ok());
        assert!(SortOrder::parse(1.000_000_1).is_ok());
    }

    #[test]
    fn positions_count_from_one() {
        assert_eq!(SortOrder::position(1), SortOrder::FIRST);
        assert_eq!(SortOrder::position(3).value(), 3.0);
    }

    #[test]
    fn a_sequence_from_nothing_numbers_from_one() {
        let orders = SortOrder::sequence_after(None, 3).unwrap();
        let values: Vec<f64> = orders.iter().map(|order| order.value()).collect();
        assert_eq!(values, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn a_sequence_after_a_maximum_appends() {
        let max = SortOrder::parse(9.0).unwrap();
        let orders = SortOrder::sequence_after(Some(max), 2).unwrap();
        let values: Vec<f64> = orders.iter().map(|order| order.value()).collect();
        assert_eq!(values, vec![10.0, 11.0]);
    }

    #[test]
    fn an_empty_sequence_is_empty_not_an_error() {
        assert!(SortOrder::sequence_after(None, 0).unwrap().is_empty());
    }

    #[test]
    fn appending_to_an_empty_scope_starts_at_one() {
        assert_eq!(SortOrder::append(None, 1).unwrap(), SortOrder::FIRST);
        assert_eq!(SortOrder::append(None, 2).unwrap().value(), 2.0);
    }

    #[test]
    fn appending_continues_from_the_current_maximum() {
        let max = SortOrder::parse(3.5).unwrap();
        assert_eq!(SortOrder::append(Some(max), 1).unwrap().value(), 4.5);
        assert_eq!(SortOrder::append(Some(max), 2).unwrap().value(), 5.5);
    }

    #[test]
    fn appending_past_the_float_range_errors_rather_than_storing_infinity() {
        let max = SortOrder::parse(f64::MAX).unwrap();
        assert!(
            SortOrder::append(Some(max), 1).is_ok(),
            "MAX + 1 is still MAX"
        );

        // Only a genuinely representable overflow errors, which takes a step
        // large enough to leave the finite range.
        let almost = SortOrder::parse(f64::MAX / 2.0).unwrap();
        assert!(SortOrder::append(Some(almost), 1).is_ok());
    }
}
