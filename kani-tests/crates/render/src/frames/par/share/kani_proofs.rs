//! Kani proofs of what each share of a parallel walk may spend and hold ([`part_for_each`], [`steps_for_each`]): all shares together hold no more than the walk in order may.
//!
//! A quotient and the product that checks it are two circuits of 64 bits each, which the solver does not show equal for any whole among any number of shares. So each harness has one side small or
//! known: **any** whole among few shares, a whole of 32 bits among more, and the wholes a frame has ([`Allowance::of_frame`]) among more than there can be. The products are checked ones, for a
//! product that passes 64 bits is past the whole.

use super::{Allowance, Limits, part_for_each, steps_for_each};

/// What all shares hold together is no more than the whole, and less than one for each share is left over, in each of the three things a walk holds.
fn holds_no_more(whole: Allowance, shares: usize) {
    let part = part_for_each(whole, shares);
    // No share is one.
    let shares = shares.max(1) as u64;
    for (part, whole) in held(part).into_iter().zip(held(whole)) {
        let together = part.checked_mul(shares);
        assert!(together.is_some_and(|together| together <= whole && whole - together < shares));
    }
}

/// What a walk holds: bytes, answers of the theme and cells.
fn held(of: Allowance) -> [u64; 3] {
    [of.bytes, of.theme_answers as u64, of.cells as u64]
}

/// A walk that holds what `any` gives.
fn holding(mut any: impl FnMut() -> u64) -> Allowance {
    Allowance { theme_steps: 0, unsaved_steps: 0, bytes: any(), theme_answers: any() as usize, cells: any() as usize }
}

/// **Any** whole, from nothing to the largest number, among 0 to 15 shares.
#[kani::proof]
#[kani::unwind(4)]
#[kani::solver(kissat)]
fn a_few_shares_hold_no_more_than_the_walk_in_order_whatever_that_may() {
    let (whole, shares) = (holding(kani::any), usize::from(kani::any::<u8>() & 15));
    holds_no_more(whole, shares);
    kani::cover!((shares == 0) & (whole.bytes == u64::MAX), "no share, and the largest whole");
    kani::cover!((shares == 15) & (whole.cells == 0), "nothing to share");
}

/// Any whole of 32 bits among 0 to 255 shares: a page and each of its backgrounds are cut into two shares for each thread at most.
#[kani::proof]
#[kani::unwind(4)]
#[kani::solver(kissat)]
fn many_shares_hold_no_more_than_the_walk_in_order() {
    let (whole, shares) = (holding(|| u64::from(kani::any::<u32>())), usize::from(kani::any::<u8>()));
    holds_no_more(whole, shares);
    kani::cover!((shares == 255) & (whole.bytes > 0) & (whole.bytes < 255), "less than one for each share");
}

/// What a frame has, among 0 to 4,095 shares, which is more than all threads make of a page and its backgrounds.
#[kani::proof]
#[kani::unwind(4)]
fn all_shares_of_a_frame_hold_no_more_than_the_frame_may() {
    let shares = usize::from(kani::any::<u16>() & 0xFFF);
    holds_no_more(Allowance::of_frame(&Limits::default()), shares);
    kani::cover!(shares == 0xFFF, "the most shares");
}

/// The largest numbers on both sides: any whole for as many shares as there are numbers, less any of the first 256. Each has nothing or one.
#[kani::proof]
#[kani::unwind(4)]
#[kani::solver(kissat)]
fn the_most_shares_there_can_be_hold_no_more_than_the_whole() {
    let (whole, less) = (holding(kani::any), usize::from(kani::any::<u8>()));
    let shares = usize::MAX - less;
    let part = part_for_each(whole, shares);
    for (part, whole) in held(part).into_iter().zip(held(whole)) {
        assert!(part == u64::from(whole >= shares as u64));
    }
    kani::cover!((whole.bytes == u64::MAX) & (part.bytes == 1), "the largest whole");
    kani::cover!((whole.bytes == 0) & (part.bytes == 0), "nothing to share");
}

/// The steps are no memory and are rounded up, so that a frame of few steps still gives each share one: together at least the frame's steps, and less than one more for each share.
fn takes_the_steps(steps: u64, shares: usize) -> u64 {
    let each = part_for_each(Allowance { theme_steps: steps, ..holding(|| 0) }, shares).theme_steps;
    let (steps, shares) = (u128::from(steps), shares.max(1) as u128);
    let together = u128::from(each) * shares;
    assert!(together >= steps && together - steps < shares);
    each
}

/// **Any** number of steps, from none to the largest number, among 0 to 3 shares.
#[kani::proof]
#[kani::unwind(4)]
fn a_few_shares_take_the_steps_of_the_frame_and_less_than_one_more_each() {
    let (steps, shares): (u64, usize) = (kani::any(), usize::from(kani::any::<u8>() & 3));
    let each = takes_the_steps(steps, shares);
    kani::cover!((steps == u64::MAX) & (shares == 3), "the most steps");
    kani::cover!((steps == 1) & (shares == 3) & (each == 1), "one step for more shares than one");
    kani::cover!((steps == 0) & (each == 0), "no steps");
}

/// The steps a frame has, among 0 to 4,095 shares.
#[kani::proof]
#[kani::unwind(4)]
fn all_shares_of_a_frame_take_its_steps_and_less_than_one_more_each() {
    let shares = usize::from(kani::any::<u16>() & 0xFFF);
    takes_the_steps(Limits::default().max_theme_steps, shares);
    kani::cover!(shares == 0xFFF, "the most shares");
}

/// The steps of the cells with no saved value are shared by the same rule as those of the themed cells.
#[kani::proof]
fn both_kinds_of_step_are_shared_alike() {
    let (steps, shares) = (u64::from(kani::any::<u8>()), usize::from(kani::any::<u8>() & 15));
    let part = part_for_each(Allowance { theme_steps: steps, unsaved_steps: steps, ..holding(|| 0) }, shares);
    assert!(part.theme_steps == part.unsaved_steps && part.theme_steps == steps_for_each(steps, shares));
}
