use super::*;

/// A box of 4 by 2.
const SIZE: Pair = (4.0, 2.0);
const UP: Pair = (0.0, 1.0);
const DOWN: Pair = (0.0, -1.0);
const LEFT: Pair = (-1.0, 0.0);
const RIGHT: Pair = (1.0, 0.0);

#[test]
fn the_middle_of_a_side_is_left_across_it_whichever_way_its_cells_face() {
    for (at, out, into) in [((2.0, 2.0), UP, DOWN), ((0.0, 1.0), LEFT, RIGHT), ((2.0, 0.0), DOWN, UP), ((4.0, 1.0), RIGHT, LEFT)] {
        assert_eq!(way_out(at, SIZE, into), out, "into the shape at {at:?}");
        assert_eq!(way_out(at, SIZE, out), out, "out of the shape at {at:?}");
        assert_eq!(cells_for(at, SIZE, out), into, "written at {at:?}");
    }
}

#[test]
fn a_point_off_the_outline_is_left_by_the_shorter_way() {
    // The middle of the slanted side of a triangle, and a point past the top.
    for cells in [LEFT, RIGHT] {
        assert_eq!(way_out((1.0, 1.0), SIZE, cells), LEFT);
    }
    for cells in [UP, DOWN] {
        assert_eq!(way_out((2.0, 2.3), SIZE, cells), UP);
    }
    assert_eq!(cells_for((1.0, 1.0), SIZE, LEFT), RIGHT);
}

#[test]
fn a_place_that_tells_no_inside_keeps_the_direction_as_it_is() {
    for way in [UP, DOWN, LEFT, RIGHT] {
        assert_eq!(way_out((2.0, 1.0), SIZE, way), way, "the exact middle");
        assert_eq!(cells_for((2.0, 1.0), SIZE, way), way);
        assert_eq!(way_out((2.0, 0.0), (4.0, 0.0), way), way, "a box of no height");
        assert_eq!(cells_for((2.0, 0.0), (4.0, 0.0), way), way);
    }
    // Along the side, nearer one end of it.
    assert_eq!(way_out((1.0, 2.0), SIZE, RIGHT), RIGHT);
    assert_eq!(way_out((1.0, 2.0), SIZE, LEFT), LEFT);
}

#[test]
fn a_corner_is_left_through_either_of_its_sides() {
    for cells in [(1.0, 1.0), (-1.0, -1.0)] {
        assert_eq!(way_out((4.0, 2.0), SIZE, cells), (1.0, 1.0));
    }
    assert_eq!(way_out((4.0, 2.0), SIZE, LEFT), RIGHT);
    assert_eq!(way_out((4.0, 2.0), SIZE, UP), UP);
}

#[test]
fn a_point_beside_the_box_keeps_its_direction_since_neither_way_crosses_the_box() {
    // Right of the box: level with its upper half, with its lower half, and past its corner. And a slanted way past the corner.
    let upright = [(5.0, 1.6), (5.0, 0.4), (5.0, 3.0)].map(|at| (at, [UP, DOWN]));
    for (at, ways) in upright.into_iter().chain([((4.5, 2.5), [(1.0, -1.0), (-1.0, 1.0)])]) {
        for way in ways {
            assert_eq!(way_out(at, SIZE, way), way, "{at:?}");
            assert_eq!(cells_for(at, SIZE, way), way, "written at {at:?}");
        }
    }
    // Level with the box, the way back crosses it.
    assert_eq!(way_out((5.0, 1.6), SIZE, LEFT), RIGHT);
    assert_eq!(cells_for((5.0, 1.6), SIZE, RIGHT), LEFT);
}

/// A shape resized to next to no width, whose side points stand on both its sides as nearly as can be told.
#[test]
fn a_point_of_a_very_thin_box_is_left_through_the_side_it_is_nearest() {
    let thin = (1.6e-9, 2.0);
    for (at, out, into) in [((0.0, 1.0), LEFT, RIGHT), ((1.6e-9, 1.0), RIGHT, LEFT)] {
        assert_eq!((way_out(at, thin, into), way_out(at, thin, out)), (out, out), "{at:?}");
        assert_eq!(cells_for(at, thin, out), into, "{at:?}");
    }
}

#[test]
fn a_way_out_that_goes_through_the_shape_is_held_as_it_is() {
    assert_eq!(cells_for((4.0, 1.0), SIZE, LEFT), LEFT);
}

#[test]
fn hostile_numbers_leave_the_direction_alone() {
    for (at, size, way) in [
        ((f64::NAN, 1.0), SIZE, UP),
        ((2.0, 2.0), (f64::NAN, 2.0), UP),
        ((2.0, 2.0), (f64::INFINITY, 2.0), UP),
        ((2.0, 2.0), (-4.0, 2.0), DOWN),
        ((2.0, 2.0), SIZE, (0.0, 0.0)),
        ((2.0, 2.0), SIZE, (f64::INFINITY, 0.0)),
    ] {
        assert_eq!(way_out(at, size, way), way);
    }
}
