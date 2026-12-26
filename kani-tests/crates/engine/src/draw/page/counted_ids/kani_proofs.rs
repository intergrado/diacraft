//! Kani proof that the `ID`s given after [`counted_highest`] are free: for any three `ID`s of a page and any number of new shapes up to the most a page holds.
use super::*;

/// Each new `ID` is one after the last, from the one after [`counted_highest`]. For **every** three `ID`s: the page refuses its first new shape exactly when one of the three lies among the last
/// million up to 2,147,483,647; else the `n`th new `ID` does not overflow, is at or under that limit, is none of the three and is above each of them that is no stray.
#[kani::proof]
#[kani::unwind(5)]
fn the_ids_of_new_shapes_are_free_and_none_overflows() {
    let ids: [u32; 3] = kani::any();
    let n: u32 = kani::any();
    kani::assume(1 <= n && n <= 1_000_000);
    let crowded = |id: u32| 2_146_483_648 <= id && id <= 2_147_483_647;
    let full = crowded(ids[0]) | crowded(ids[1]) | crowded(ids[2]);
    let stray = (ids[0] > 2_147_483_647) | (ids[1] > 2_147_483_647) | (ids[2] > 2_147_483_647);
    let highest = counted_highest(ids);
    assert_eq!(highest.checked_add(1).is_none(), full);
    if !full {
        let new = highest.checked_add(n);
        assert!(new.is_some_and(|new| new <= 2_147_483_647));
        let new = new.unwrap_or(0);
        assert!(new != ids[0] && new != ids[1] && new != ids[2]);
        assert!(ids[0] > 2_147_483_647 || ids[0] < new);
        assert!(ids[1] > 2_147_483_647 || ids[1] < new);
        assert!(ids[2] > 2_147_483_647 || ids[2] < new);
        kani::cover!(new == 2_147_483_647, "the last ID up to the limit");
        kani::cover!(stray & (new == 3), "a page of 1, 2 and a stray");
    }
    kani::cover!(full & stray, "a page with a stray and no room");
}
