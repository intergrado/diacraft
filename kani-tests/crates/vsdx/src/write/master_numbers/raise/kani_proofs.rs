//! Kani proofs of the raise of a master's shape numbers, for **every** number.
//!
//! **Not proved here:** the walk that finds the lowest number and gives each shape its new one, which is over a tree and a map. A property test holds it on whole files.

use super::{LOWEST_SHOWN, named_after, raise_from, raised};

/// A master of three shapes numbered in **any** way that a save raises: none has a number under the first that is shown, all are raised by one amount, their order and
/// their differences stay, none gets the number of a deleted member, and the next save raises nothing. A master with no number under 4 keeps its numbers.
#[kani::proof]
fn the_numbers_of_a_master_are_raised_by_one_amount_and_stay_in_order() {
    let ids: [u32; 3] = kani::any();
    let low = ids[0].min(ids[1]).min(ids[2]);
    let Some(raise) = raise_from(low) else {
        assert!(low >= LOWEST_SHOWN);
        return;
    };
    assert!(low < LOWEST_SHOWN);
    let (Some(first), Some(second), Some(third)) = (raised(ids[0], raise), raised(ids[1], raise), raised(ids[2], raise)) else {
        kani::cover!(true, "a master with a number that cannot be raised");
        return;
    };
    let new = [first, second, third];
    let mut at = 0;
    while at < 3 {
        assert!((new[at] > LOWEST_SHOWN) & (new[at] < u32::MAX));
        assert!(new[at] - ids[at] == raise);
        let next = (at + 1) % 3;
        assert!((new[at] < new[next]) == (ids[at] < ids[next]));
        assert!(new[at].abs_diff(new[next]) == ids[at].abs_diff(ids[next]));
        at += 1;
    }
    assert!(raise_from(new[0].min(new[1]).min(new[2])).is_none());
    kani::cover!(low == 0, "a shape numbered 0");
    kani::cover!((low == 3) & (first == u32::MAX - 1), "the lowest number that is raised beside the largest that fits");
    kani::cover!((new[0] == ids[1]) & (ids[2] == new[1]), "each shape takes the number that another had");
}

/// **Any** number that something in a master of three shapes says, once the master is raised: it names the same shape as before, and none where it named none. 0, which a shape with no number is read
/// with, stays 0 where no shape is numbered 0, and nothing else becomes 0.
#[kani::proof]
fn a_number_names_the_same_shape_after_the_raise_or_none() {
    let ids: [u32; 3] = kani::any();
    let Some(raise) = raise_from(ids[0].min(ids[1]).min(ids[2])) else { return };
    let (Some(first), Some(second), Some(third)) = (raised(ids[0], raise), raised(ids[1], raise), raised(ids[2], raise)) else { return };
    let held = |id: u32| (id == ids[0]) | (id == ids[1]) | (id == ids[2]);
    let said: u32 = kani::any();
    let after = named_after(said, raise, held).unwrap_or(said);
    assert!((after == first) == (said == ids[0]));
    assert!((after == second) == (said == ids[1]));
    assert!((after == third) == (said == ids[2]));
    assert!((after == 0) == ((said == 0) & !held(0)));
    kani::cover!(!held(said) & (after != said), "a number of no shape that a shape is given");
    kani::cover!(!held(said) & (after == 1) & (said != 1), "one that cannot be raised");
    kani::cover!(!held(said) & (after == said), "a number that stays");
}

/// A number is raised just where the sum is under the number of a deleted member, whatever is added to it: nothing wraps.
#[kani::proof]
fn a_number_is_raised_just_where_the_sum_is_a_number_of_a_shape() {
    let (id, raise): (u32, u32) = kani::any();
    let sum = u64::from(id) + u64::from(raise);
    match raised(id, raise) {
        Some(new) => assert!((u64::from(new) == sum) & (sum < u64::from(u32::MAX))),
        None => assert!(sum >= u64::from(u32::MAX)),
    }
    kani::cover!(sum == u64::from(u32::MAX), "the number of a deleted member");
    kani::cover!(sum > u64::from(u32::MAX), "a sum that no number holds");
}
