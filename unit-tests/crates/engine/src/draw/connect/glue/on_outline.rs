//! Which of its direction and the opposite a line leaves a connection point on the outline of its shape's box by, asked of [`point_way`] itself: the one that goes out of the box, and the direction
//! as it is where neither does.

use super::off_outline::{DOWN, LEFT, RIGHT, UP, axis, way, way_posed};
use super::*;

const SIZE: P = (4.0, 2.0);

/// The middle of each side of the box, with the way out of it and the way into the box.
const MIDDLES: [(P, P, P); 4] = [((2.0, 2.0), UP, DOWN), ((0.0, 1.0), LEFT, RIGHT), ((2.0, 0.0), DOWN, UP), ((4.0, 1.0), RIGHT, LEFT)];

#[test]
fn a_point_on_the_outline_is_left_by_the_way_that_goes_out_of_the_box() {
    for (at, out, into) in MIDDLES {
        for cells in [out, into] {
            assert_eq!(way(SIZE, at, cells), axis(out), "{at:?} facing {cells:?}");
        }
    }
    // Along the side neither goes out, however near an end of it the point is.
    for cells in [LEFT, RIGHT] {
        assert_eq!(way(SIZE, (1.0, 2.0), cells), axis(cells));
    }
    // A corner goes out through both its sides.
    for (cells, out) in [(LEFT, RIGHT), (RIGHT, RIGHT), (DOWN, UP), (UP, UP)] {
        assert_eq!(way(SIZE, SIZE, cells), axis(out), "the corner, facing {cells:?}");
    }
}

#[test]
fn a_turned_and_a_mirrored_box_are_read_in_their_own_frames() {
    let quarter = [("Angle", std::f64::consts::FRAC_PI_2)];
    for (at, out, into) in MIDDLES {
        for cells in [out, into] {
            assert_eq!(way_posed(SIZE, at, cells, &quarter), axis((-out.1, out.0)), "{at:?} facing {cells:?}, turned");
            assert_eq!(way_posed(SIZE, at, cells, &[("FlipX", 1.0)]), axis((-out.0, out.1)), "{at:?} facing {cells:?}, mirrored");
        }
    }
}

#[test]
fn a_box_of_no_area_leaves_the_direction_as_it_is() {
    for cells in [UP, DOWN] {
        assert_eq!(way((4.0, 0.0), (2.0, 0.0), cells), axis(cells));
    }
}
