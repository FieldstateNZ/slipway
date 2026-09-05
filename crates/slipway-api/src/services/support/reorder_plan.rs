//! The reorder rule, as a pure function.

use std::collections::HashSet;
use std::hash::Hash;

use crate::repositories::ordered_row::OrderedRow;

/// A reorder named an id that is not in the scope being reordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownId<Id>(
    /// The offending id, so the caller can name it in the error message.
    pub Id,
);

/// Works out the final sequence of a scope after a reorder.
///
/// The spec's rule reads "ids omitted from the array keep their existing order and
/// are sorted after the supplied set", which cannot be taken literally — keeping
/// an existing position *and* moving after the supplied block are different
/// instructions, and a list where the supplied items are numbered 1, 2, 3 while an
/// omitted item keeps its old position of 2 has no defined order at all. The
/// resolution: **relative** order is what the omitted items keep. They are
/// renumbered, but among themselves nothing moves, and the whole group lands after
/// every id the caller named.
///
/// The tie-break for equal `sort_order` values is `created_at`, then `id`. Nothing
/// stops a caller from patching two rows to the same position, and a reorder that
/// shuffled such a pair unpredictably would be worse than one that picks a rule and
/// keeps it.
///
/// Pure, and generic over the id type, so the item and step reorders are the same
/// code with the same tests rather than two implementations that drift.
///
/// # Errors
///
/// [`UnknownId`] when `requested` names something outside `existing` — for the API
/// that means an id from another workspace, or a deleted one, and it fails the whole
/// request rather than silently reordering the rest.
pub fn plan_reorder<Id>(
    existing: Vec<OrderedRow<Id>>,
    requested: &[Id],
) -> Result<Vec<Id>, UnknownId<Id>>
where
    Id: Copy + Eq + Ord + Hash,
{
    let known: HashSet<Id> = existing.iter().map(|row| row.id).collect();
    if let Some(unknown) = requested.iter().find(|id| !known.contains(id)) {
        return Err(UnknownId(*unknown));
    }

    let named: HashSet<Id> = requested.iter().copied().collect();
    let mut trailing: Vec<OrderedRow<Id>> = existing
        .into_iter()
        .filter(|row| !named.contains(&row.id))
        .collect();

    trailing.sort_by(|left, right| {
        left.sort_order
            .value()
            .total_cmp(&right.sort_order.value())
            .then_with(|| left.created_at.cmp(&right.created_at))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut sequence = Vec::with_capacity(requested.len() + trailing.len());
    sequence.extend_from_slice(requested);
    sequence.extend(trailing.into_iter().map(|row| row.id));

    Ok(sequence)
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeZone, Utc};

    use super::*;
    use crate::models::sort_order::SortOrder;

    /// Distinct, ordered ids without needing uuids.
    type Id = u8;

    fn at(second: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(second, 0).single().unwrap_or_default()
    }

    fn row(id: Id, order: f64) -> OrderedRow<Id> {
        OrderedRow {
            id,
            sort_order: SortOrder::parse(order).unwrap(),
            created_at: at(i64::from(id)),
        }
    }

    #[test]
    fn a_complete_list_lands_in_the_order_supplied() {
        let existing = vec![row(1, 1.0), row(2, 2.0), row(3, 3.0)];
        assert_eq!(plan_reorder(existing, &[3, 1, 2]).unwrap(), vec![3, 1, 2]);
    }

    #[test]
    fn omitted_ids_keep_their_relative_order_and_follow_the_named_ones() {
        let existing = vec![row(1, 1.0), row(2, 2.0), row(3, 3.0), row(4, 4.0)];
        // 3 is named, so it leads; 1, 2, 4 follow in their existing relative order.
        assert_eq!(plan_reorder(existing, &[3]).unwrap(), vec![3, 1, 2, 4]);
    }

    #[test]
    fn omitted_ids_follow_even_when_they_currently_sort_first() {
        let existing = vec![row(1, 1.0), row(2, 2.0), row(3, 3.0)];
        // 1 currently sorts first but is not named, so it goes behind 3 and 2.
        assert_eq!(plan_reorder(existing, &[3, 2]).unwrap(), vec![3, 2, 1]);
    }

    #[test]
    fn equal_positions_are_broken_by_creation_time_then_id() {
        // Same sort_order; created_at is derived from the id, so 5 precedes 9.
        let existing = vec![row(9, 2.0), row(5, 2.0), row(1, 1.0)];
        assert_eq!(plan_reorder(existing, &[1]).unwrap(), vec![1, 5, 9]);
    }

    #[test]
    fn an_unknown_id_fails_the_whole_plan() {
        let existing = vec![row(1, 1.0), row(2, 2.0)];
        assert_eq!(plan_reorder(existing, &[1, 7]), Err(UnknownId(7)));
    }

    #[test]
    fn naming_nothing_leaves_the_existing_sequence_alone() {
        let existing = vec![row(2, 5.0), row(1, 9.0)];
        assert_eq!(plan_reorder(existing, &[]).unwrap(), vec![2, 1]);
    }

    #[test]
    fn an_empty_scope_plans_nothing() {
        let existing: Vec<OrderedRow<Id>> = Vec::new();
        assert!(plan_reorder(existing, &[]).unwrap().is_empty());
    }
}
