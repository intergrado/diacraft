//! Kani proofs of how the memory of the read that measures a save is shared out ([`read_limits`]): what the file inflates to and all that the read may hold beside it, its trees among them, never pass the
//! room.
//!
//! The law is stated in bytes, each item at what it stands for. A tree is weighed in the same items by the read (`read/shapes_held/trees.rs`). **Any** room and size with **any** caps at once does not
//! finish, so one harness has the caps the reader comes with and the other has small ones.
//!
//! And a proof of the choice of the outlines that are written as paths ([`that_fit_beside`]), over what each is counted for. **Not proved here:** that a read takes no more for an outline than is counted.
//! It holds for outlines of lines in one set, by the property test of the budget, and not for curves, rounded corners and sections that are written twice.

use super::{read_limits, that_fit, that_fit_beside};
use crate::{Limits, index};

/// The outlines under proof: a first, a last and two between.
const OUTLINES: usize = 4;

/// The reader's limits with these caps on the items a read takes and on those it may hold at once, the two that [`read_limits`] lowers.
fn capped(items: usize, held: usize) -> Limits {
    Limits { max_items: items, max_held_items: held, ..Limits::default() }
}

/// [`read_limits`] of `held` in `room` under `caps`: there are limits exactly when what is held is within the room. All that the read may hold at once is then within what is left beside it, it may take no
/// more items than that, and neither cap is raised. Where a cap does not stop them, they leave less than an item. → the limits.
fn shares_the_room(held: u64, room: u64, caps: &Limits) -> Option<Limits> {
    let got = read_limits(held, room, caps);
    assert!(got.is_some() == (held <= room));
    let got = got?;
    let left = room - held;
    for (cap, own) in [(got.max_held_items, caps.max_held_items), (got.max_items, caps.max_items)] {
        // Checked: a product that passes 64 bits is past the room.
        let bytes = (cap as u64).checked_mul(index::ITEM_BYTES);
        assert!(bytes.is_some_and(|bytes| bytes <= left));
        assert!(cap <= own);
        assert!(cap == own || left - bytes.unwrap_or(0) < index::ITEM_BYTES);
    }
    assert!(got.max_read_xml_nodes == caps.max_read_xml_nodes);
    Some(got)
}

/// **Every** room and **every** size of what is held, from nothing to the largest number, under the caps the reader comes with.
#[kani::proof]
#[kani::unwind(3)]
fn what_a_read_holds_with_its_tree_and_its_model_is_never_past_the_room() {
    let (held, room): (u64, u64) = (kani::any(), kani::any());
    let caps = Limits::default();
    let got = shares_the_room(held, room, &caps);
    let (all, items) = got.as_ref().map_or((0, 0), |got| (got.max_held_items, got.max_items));
    kani::cover!((room == u64::MAX) & (held == 0) & (items == caps.max_items), "the largest room");
    kani::cover!(got.is_some() & (held == room) & (all == 0) & (items == 0), "no room is left");
    kani::cover!((items > 0) & (items < caps.max_items) & (all == items), "both caps are lowered");
    kani::cover!((all > items) & (items == caps.max_items), "every item that a read may take is let in, and there is room for trees beside them");
    kani::cover!(got.is_none() & (room == 0), "what is held is past the room");
}

/// Any caps of 16 bits, none among them, in any room of 32 bits.
#[kani::proof]
#[kani::unwind(3)]
fn a_read_with_small_caps_never_passes_the_room_nor_them() {
    let (held, room) = (u64::from(kani::any::<u32>()), u64::from(kani::any::<u32>()));
    let caps = capped(usize::from(kani::any::<u16>()), usize::from(kani::any::<u16>()));
    let got = shares_the_room(held, room, &caps);
    let (all, items) = got.as_ref().map_or((0, 0), |got| (got.max_held_items, got.max_items));
    kani::cover!((caps.max_held_items == 0) & (items > 0), "nothing may be held");
    kani::cover!((all == 65_535) & (items == 65_535), "both have their caps");
}

/// The items of the first `kept` of `needs` together, in numbers that hold any sum of them.
fn first(needs: &[usize; OUTLINES], kept: usize) -> u128 {
    (0..OUTLINES).map(|at| if at < kept { needs[at] as u128 } else { 0 }).sum()
}

/// `kept` is the count of the first of `needs` that fit `room`: they are within it, and one more is not.
fn is_what_fits(needs: &[usize; OUTLINES], kept: usize, room: usize) {
    assert!(kept <= OUTLINES);
    assert!(first(needs, kept) <= room as u128);
    assert!(kept == OUTLINES || first(needs, kept + 1) > room as u128);
}

/// **The outlines that are written as paths are never past the room, and no more of them are left out than must be**: whatever each takes, they are the most of the first ones that fit. Where not all
/// fit what a read left, they and the margin fit it.
#[kani::proof]
#[kani::unwind(6)] // one more than the outlines, and the end
fn the_outlines_written_are_the_most_of_the_first_ones_that_fit() {
    let needs: [usize; OUTLINES] = [kani::any(), kani::any(), kani::any(), kani::any()];
    let (left, margin): (usize, usize) = (kani::any(), kani::any());
    is_what_fits(&needs, that_fit(needs.into_iter(), left), left);

    let kept = that_fit_beside(needs.into_iter(), left, margin);
    let all_fit = first(&needs, OUTLINES) <= left as u128;
    if all_fit {
        assert!(kept == OUTLINES);
    } else {
        is_what_fits(&needs, kept, left.saturating_sub(margin));
    }
    kani::cover!(all_fit & (needs[3] == usize::MAX), "one that takes all there is, after three that take nothing");
    kani::cover!(!all_fit & (kept == 3) & (margin > 0), "all but the last");
    kani::cover!(!all_fit & (kept == 0) & (margin > left) & (needs[0] > 0), "a margin past what is left");
    kani::cover!((kept == 1) & (needs[2] == 0), "a small one after one that does not fit");
}
