use super::*;

pub(super) fn cost() -> InstanceCost {
    InstanceCost { first_model: 100, each_model: 10, first_memo: 1000, each_memo: 500, each_steps: 5 }
}

#[test]
fn a_take_that_does_not_fit_takes_nothing() {
    let mut room = Allowance { limit: 4_000, model: 0, memo: vec![0, 0], instance: 0 };
    let on = BTreeMap::from([(0_usize, 4_u64)]);
    // 100 of the master, 130 of the instances and 2500 of memo.
    assert!(room.take(100, Some(&cost()), &on));
    assert_eq!((room.model, room.memo.clone()), (230, vec![2500, 0]));
    let other = BTreeMap::from([(1_usize, 2_u64)]);
    // The other page asks less than the first, so only the model counts for it: 230 + 210 + 2500 fit.
    assert!(room.take(100, Some(&cost()), &other));
    assert!(!room.take(1_100, None, &BTreeMap::new()));
    assert_eq!((room.model, room.memo.clone()), (440, vec![2500, 1500]));
}

/// The finish works a large page out in parts: the instances take the room of a part of their page, and one that is more than a part by itself takes its own.
#[test]
fn the_instances_of_a_page_take_the_room_of_what_is_worked_out_at_once() {
    const MIB: u64 = 1 << 20;
    let of = |memo: u64| InstanceCost { first_model: 100, each_model: 10, first_memo: memo, each_memo: memo, each_steps: 5 };
    let on = BTreeMap::from([(0_usize, 1_000_u64)]);
    let room = || Allowance { limit: 64 * MIB, model: 0, memo: vec![0], instance: 0 };
    assert!(room().take(100, Some(&of(MIB)), &on), "1000 MiB to remember, some 37 at a time");
    assert!(!room().take(30 * MIB, Some(&of(MIB)), &on), "34 MiB are no room for a part");
    assert!(!room().take(100, Some(&of(65 * MIB)), &on), "one instance is past the room");
    let mut room = room();
    assert!(room.take(100, Some(&of(50 * MIB)), &on));
    assert!(!room.take(15 * MIB, None, &BTreeMap::new()), "an instance taken before still has to be worked out");
}
