//! The passes of a PNG: together they take every pixel of the picture, and each once.

use super::{Pass, passes};
use crate::MAX_SIDE;

/// The place in the line of `pass` that the pixel in the column `x` of the row `y` has. `None` when the pass does not take it.
fn taken(pass: &Pass, x: usize, y: usize) -> Option<usize> {
    let (across, down) = (x.checked_sub(pass.left)?, y.checked_sub(pass.top)?);
    (across % pass.across == 0 && down % pass.down == 0).then_some(across / pass.across)
}

/// The pass that takes any pixel of any picture: there is one, and the pixel stands inside its line. No pass is without a pixel. Answers how many passes there are.
fn check(is_interlaced: bool) -> usize {
    // Drawn as 16 bits: `MAX_SIDE` is less, and a wider number only gives the solver more to look at.
    let side = || usize::from(kani::any_where(|side: &u16| *side >= 1 && u32::from(*side) <= MAX_SIDE));
    let (width, height) = (side(), side());
    let (x, y) = (usize::from(kani::any::<u16>()), usize::from(kani::any::<u16>()));
    // A pixel of the picture.
    kani::assume(x < width && y < height);
    let (mut count, mut all) = (0_usize, 0_usize);
    for pass in passes(width, height, is_interlaced) {
        assert!(pass.width >= 1 && pass.top < height && pass.left < width);
        all += 1;
        if let Some(at) = taken(&pass, x, y) {
            assert!(at < pass.width);
            count += 1;
        }
    }
    assert!(count == 1);
    all
}

/// The two kinds have a harness each, because a list that is one of two costs the solver far more than one that is known.
#[kani::proof]
#[kani::unwind(9)]
fn every_pixel_is_in_one_of_the_seven_passes() {
    let all = check(true);
    kani::cover!(all == 7, "all seven");
    kani::cover!(all == 1, "a picture of one pixel");
}

#[kani::proof]
#[kani::unwind(3)]
fn every_pixel_of_a_picture_that_is_not_interlaced_is_in_its_one_pass() {
    assert!(check(false) == 1);
}
