//! What a space of a dock gets of its length (`counted`, `portion`), and what a border between two spaces does (`moved`).
//!
//! **Whose numbers these are.** A share comes back from the person's settings, where `DocksPrefs::bring_into_range` holds it from 0 to 20,000 (`kept/docks_prefs`), or is a height over the
//! average (`shares_from`). The heights of a border are those `heights` gave: 0 in a dock of no length, else points of the screen. The least is `LEAST_H` or `LEAST_W`, 80 or 200.
//!
//! **What is not proved here:** `heights` as a whole, whose passes divide by a sum of the shares again and again. It goes in passes: each gives every space its `portion` or the least, and gives
//! the least from then on to those whose portion was lower. So it ends after as many passes as there are spaces, and each height is the least or a portion. That the heights fill the room and none
//! is lower than the least by more than a hair is held by `the_heights_fill_the_room_for_every_set_of_shares` of the unit tests.
use super::*;

/// `moved` between the first two of three spaces or the last two, for **any** heights that `heights` gives and a move by **any** number, NaN and both infinities included: no panic, the space
/// above the border is neither lower than the least (or half of what the two have, where that is less) nor higher than both, and the space that is not beside the border stays. There is no border
/// after the last space.
macro_rules! border {
    ($name:ident, $least:expr) => {
        #[kani::proof]
        #[kani::unwind(5)]
        fn $name() {
            let before = [height(), height(), height()];
            let (at, by): (usize, f32) = (kani::any(), kani::any());
            let Some(after) = moved(&before, at, by, $least) else {
                assert!(at >= 2);
                return;
            };
            assert!((at < 2) & (after.len() == 3));
            let (above, other) = if at == 0 { (after[0], 2) } else { (after[1], 0) };
            let both = if at == 0 { before[0] + before[1] } else { before[1] + before[2] };
            assert!((above <= both) & ((above >= $least) | (above >= both / 2.0)));
            assert!(after[other].to_bits() == before[other].to_bits());
            kani::cover!(by.is_nan(), "a move by no number");
            kani::cover!((above == $least) & (by < 0.0), "a border that stops at the least height");
            kani::cover!(both == 0.0, "two spaces of no height");
            kani::cover!((above < $least) & (above > 0.0), "two spaces that do not hold two least heights");
        }
    };
}

border!(a_border_beside_the_drawing_moves_between_its_ends, 80.0);
border!(a_border_above_or_below_the_drawing_moves_between_its_ends, 200.0);

/// `moved`, the space under the border: what the one above gains it gives up, so that it is not lower than the least either (or half of what the two have), and never under 0.
macro_rules! under_the_border {
    ($name:ident, $least:expr) => {
        #[kani::proof]
        #[kani::unwind(4)]
        fn $name() {
            let before = [height(), height()];
            let after = moved(&before, 0, kani::any(), $least).expect("a border between two");
            let both = before[0] + before[1];
            assert!(after[1] == both - after[0]);
            assert!((after[1] >= $least) | (after[1] >= both / 2.0));
            kani::cover!(after[1] == $least, "a border that stops at the least height of the space under it");
            kani::cover!(after[1] > before[1], "a border that goes up");
        }
    };
}

under_the_border!(the_space_under_a_border_beside_the_drawing_keeps_its_least, 80.0);
under_the_border!(the_space_after_a_border_above_or_below_the_drawing_keeps_its_least, 200.0);

/// The largest share the settings give back.
const MOST_SHARE: f32 = 20_000.0;
/// A length no screen has, in points.
const MOST_LENGTH: f32 = 1_048_576.0;
/// Far less than a length that is a difference of two places on a screen.
const LEAST_LENGTH: f32 = 1.0e-30;

/// A height that `heights` gives.
fn height() -> f32 {
    let height: f32 = kani::any();
    kani::assume((height == 0.0) | ((LEAST_LENGTH <= height) & (height <= MOST_LENGTH)));
    height
}

/// `counted` for **any** number: a finite one above 0, and the share itself where it is one.
#[kani::proof]
fn a_share_counts_as_a_number_above_nothing() {
    let share: f32 = kani::any();
    let found = counted(share);
    assert!(found.is_finite() & (found > 0.0));
    assert!((found == share) | ((found == 1.0) & !(share.is_finite() & (share > 0.0))));
    kani::cover!(share.is_nan(), "a share that is no number");
    kani::cover!((share > 0.0) & (share < f32::MIN_POSITIVE), "the smallest shares");
}

/// `portion` for **any** share from the settings, any length left and any sum of shares that holds this one: a finite number of points, never under 0.
#[kani::proof]
fn a_space_gets_a_number_of_points() {
    let (left, share, free): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
    kani::assume((0.0 <= left) & (left <= MOST_LENGTH));
    kani::assume(!(share > MOST_SHARE));
    kani::assume((counted(share) <= free) & (free <= 32.0 * MOST_SHARE));
    let found = portion(left, share, free);
    assert!(found.is_finite() & (found >= 0.0));
    kani::cover!(share.is_nan() & (found > 0.0), "a share that is no number is an ordinary one");
    kani::cover!(found > 1000.0, "a high space");
}
