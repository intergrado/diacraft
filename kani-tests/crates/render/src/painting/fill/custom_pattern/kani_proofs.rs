//! Kani harnesses of the box that a fill repeats ([`tile_box`]). Its two sides are worked out alike and apart from one another, so each harness takes one of them.

use super::*;

/// A box in sixteenths of a unit with a side of no length or of one, under a master's own scale of `$own`: the box holds the frame, each side has a length, and a side of none is
/// [`SIDE_OF_NO_LENGTH_IN`] on paper from the line's place on.
macro_rules! a_tile_has_a_length_on_each_side {
    ($harness:ident, $own:expr) => {
        #[kani::proof]
        fn $harness() {
            // The attribute of the proof drops the brackets round a macro's argument: named, `1.0 / 48.0` stays one number.
            let own: f64 = $own;
            let (at, wide): (i16, u16) = (kani::any(), kani::any());
            let (x0, y0) = (f64::from(at) / 16.0, 2.0);
            let (x1, y1) = (x0 + f64::from(wide) / 16.0, 3.0);
            let Ok(out) = tile_box(Rect::new(x0, y0, x1, y1), own) else { panic!("a box on the grid was refused") };
            assert!((out.y0 == y0) & (out.y1 == y1));
            assert!((out.x0 == x0) & (out.x1 >= x1) & (out.x1 > out.x0));
            if wide > 0 {
                assert!(out.x1 == x1);
            } else {
                let side = SIDE_OF_NO_LENGTH_IN / own;
                assert!((out.x1 - out.x0 - side).abs() <= side * 1.0e-6);
            }
            kani::cover!(wide == 0, "an upright line");
            kani::cover!(wide > 0, "a box");
        }
    };
}

a_tile_has_a_length_on_each_side!(a_tile_has_a_length_on_each_side_at_full_size, 1.0);
a_tile_has_a_length_on_each_side!(a_tile_has_a_length_on_each_side_at_a_quarter_inch_to_the_foot, 1.0 / 48.0);
a_tile_has_a_length_on_each_side!(a_tile_has_a_length_on_each_side_at_a_hundred_to_one, 100.0);

/// [`tile_box`] of a frame of **any** four numbers at full size: unusable just when one of them is no finite number, and else a box that holds the frame and begins where it does.
#[kani::proof]
fn a_tile_of_any_frame_holds_it_or_cannot_be_used() {
    let (x0, x1, y1): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(!((x0 > x1) | (y1 < 0.0)));
    kani::assume(!x0.is_infinite() & !x1.is_infinite());
    let finite = x0.is_finite() & x1.is_finite() & y1.is_finite();
    match tile_box(Rect::new(x0, 0.0, x1, y1), 1.0) {
        Ok(out) => {
            assert!(finite & (out.x0 == x0) & (out.x1 >= x1) & (out.y0 == 0.0) & (out.y1 >= y1));
            assert!(out.y1 > out.y0);
        }
        Err(why) => {
            assert!(!finite & matches!(why, Why::Unusable));
        }
    }
    kani::cover!(finite & (y1 == 0.0), "a level line");
    kani::cover!(x0.is_nan(), "no number");
}
