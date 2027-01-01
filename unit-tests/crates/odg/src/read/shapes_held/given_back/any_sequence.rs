//! What holds of a read after any sequence of taking and giving back, whatever each step says.

use proptest::prelude::*;

use crate::limits::Limits;
use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, Reader};

#[derive(Clone, Copy, Debug)]
enum Step {
    Take(usize),
    TakeCells(usize),
    GiveBack(usize),
}

/// A number of items: a few, about as many as a read here may take, and more than any read has.
fn number() -> impl Strategy<Value = usize> {
    prop_oneof![6 => 0..=30usize, 2 => 30..=200usize, 1 => Just(usize::MAX)]
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![4 => number().prop_map(Step::Take), 1 => number().prop_map(Step::TakeCells), 4 => number().prop_map(Step::GiveBack)]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2048,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_read_has_the_room_it_began_with_and_gives_back_no_more_than_that(
        max_items in prop_oneof![8 => 0..=200usize, 1 => Just(usize::MAX)],
        steps in proptest::collection::vec(step(), 0..40),
    ) {
        let limits = Limits { max_items, ..Limits::default() };
        let mut r = Reader::new(&limits);
        let all = max_items as u128;
        // What was ever taken and given back, and the most given back at once, in numbers that never go over.
        let (mut taken, mut given_back, mut most) = (0u128, 0u128, 0u128);
        for step in steps {
            let (items, room) = (u128::from(r.report.work.items), r.items_room());
            match step {
                Step::Take(n) => {
                    let is_taken = r.take_items(n).is_ok();
                    prop_assert_eq!(is_taken, n <= room, "{:?} with room for {}", step, room);
                    taken += if is_taken { n as u128 } else { 0 };
                }
                Step::TakeCells(n) => {
                    let is_taken = r.take_cells(n).is_ok();
                    taken += if is_taken { (n * ITEMS_PER_CELL) as u128 } else { 0 };
                }
                Step::GiveBack(n) => {
                    r.give_back(n);
                    let back = items - u128::from(r.report.work.items);
                    prop_assert_eq!(back, (n as u128).min(items).min(all - given_back), "{:?}", step);
                    given_back += back;
                    most = most.max(back);
                }
            }
            let items = u128::from(r.report.work.items);
            prop_assert_eq!(items, taken - given_back);
            prop_assert_eq!(items + r.items_room() as u128, all, "what is taken and the room");
            prop_assert!(items + given_back <= 2 * all, "what stays and what came back");
            prop_assert_eq!(u128::from(r.report.work.cost().transient_bytes()), (most * ITEM_BYTES as u128).min(u128::from(u64::MAX)));
        }
    }
}
