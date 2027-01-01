//! The numbers of the open drawings: none is given twice, and none wraps.

use super::Counter;

/// From any number that was given last: the next is one more, and once every number has been given there is no other, however often a window asks.
#[kani::proof]
fn a_number_is_never_given_twice_and_does_not_wrap() {
    let last: u32 = kani::any();
    let mut counter = Counter { last };
    let next = counter.next_id();
    match next {
        Some(id) => {
            assert!(u64::from(id.0.get()) == u64::from(last) + 1);
            // The one behind it is another again: from any state each is above all before it.
            assert!(counter.next_id().is_none_or(|then| then.0.get() > id.0.get()));
        }
        None => {
            assert!(last == u32::MAX);
            assert!(counter.next_id().is_none() && counter.last == u32::MAX);
        }
    }
    kani::cover!(last == 0, "the first drawing");
    kani::cover!(last == u32::MAX - 1, "the last number");
    kani::cover!(next.is_none(), "every number has been given");
}
