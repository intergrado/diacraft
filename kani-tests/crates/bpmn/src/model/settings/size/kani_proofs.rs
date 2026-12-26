//! No size of a setting wraps, and none is past a limit without a word.

use super::{KeepLimits, Measure, Past};

fn any_measure() -> Measure {
    Measure { bytes: kani::any(), items: kani::any(), depth: kani::any() }
}

/// Any limits below the largest number there is, which is where a sum stops.
fn any_limits() -> KeepLimits {
    let below = || kani::any_where(|limit: &usize| *limit < usize::MAX);
    KeepLimits { bytes_each: below(), items_each: below(), depth: below(), bytes: below(), items: below(), entries: below(), written: below() }
}

/// The sum of `one` and `more`, when it is at most `limit`.
fn within(one: usize, more: usize, limit: usize) -> Option<usize> {
    one.checked_add(more).filter(|sum| *sum <= limit)
}

/// Any item after any others: it is counted when both sums are inside the limits of one setting, and else the limit that is passed is the answer, the items first.
#[kani::proof]
fn an_item_is_counted_or_its_limit_is_told() {
    let (before, bytes, limits) = (any_measure(), kani::any(), any_limits());
    let mut after = before;
    let taken = after.take(bytes, &limits);
    let (items, bytes) = (within(before.items, 1, limits.items_each), within(before.bytes, bytes, limits.bytes_each));
    match (items, bytes) {
        (Some(items), Some(bytes)) => assert!(taken == Ok(()) && after == Measure { bytes, items, depth: before.depth }),
        (None, _) => assert!(taken == Err(Past::Items)),
        (Some(_), None) => assert!(taken == Err(Past::Bytes)),
    }
    kani::cover!(taken.is_ok() && after.bytes == limits.bytes_each, "a setting at its limit");
    kani::cover!(taken == Err(Past::Bytes), "one past it");
}

/// Any two sizes: together they are their sums when both are inside the limits of all settings, and else there is no answer.
#[kani::proof]
fn two_sizes_have_a_sum_inside_the_limits_or_none() {
    let (one, more, limits) = (any_measure(), any_measure(), any_limits());
    let sum = one.with(more, &limits);
    let exact = within(one.bytes, more.bytes, limits.bytes).zip(within(one.items, more.items, limits.items));
    assert!(sum == exact.map(|(bytes, items)| Measure { bytes, items, depth: one.depth.max(more.depth) }));
    kani::cover!(sum.is_some_and(|sum| sum.bytes == limits.bytes && sum.items == limits.items), "both at their limits");
    kani::cover!(sum.is_none(), "one past its limit");
}
