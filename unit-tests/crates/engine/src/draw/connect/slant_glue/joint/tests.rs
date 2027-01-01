use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

const MIDDLE: P = (5.0, 5.0);

const LEFT: P = (-1.0, 0.0);
const RIGHT: P = (1.0, 0.0);
const UP: P = (0.0, 1.0);
const NONE: P = (0.0, 0.0);
const HALF: P = (0.5, 0.5);

/// Where an end goes that the other rules put at `at` on a box of 4 by 2 round (5, 5), whose points stand at the shares `points` of it and face these ways.
fn end(points: &[(P, P)], at: P) -> P {
    let mut shape = ShapeBuilder::new(1);
    for (name, value) in [("PinX", 5.0), ("PinY", 5.0), ("Width", 4.0), ("Height", 2.0), ("LocPinX", 2.0), ("LocPinY", 1.0)] {
        shape = shape.cell(name, &value.to_string());
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let reader = Reader::new(&doc);
    let target = reader.find(1, 1).unwrap();
    let whole = Whole { id: 1, at: &target, in_box: ((3.0, 4.0), (7.0, 6.0)) };
    let point = |(index, &((x, y), (dir_x, dir_y))): (u32, &(P, P))| ConnectionPoint { index, x: 3.0 + 4.0 * x, y: 4.0 + 2.0 * y, dir_x, dir_y };
    let points: Vec<ConnectionPoint> = (0..).zip(points).map(point).collect();
    into_the_joint(&reader, &whole, &points, at)
}

#[test]
fn a_line_runs_to_the_middle_of_a_joint_along_the_ways_that_two_of_its_points_face() {
    let joint = [(HALF, UP), (HALF, RIGHT), (HALF, LEFT)];
    for at in [(3.0, 5.0), (7.0, 5.0), (3.2, 5.0), (7.0, 5.6)] {
        assert_eq!(end(&joint, at), MIDDLE, "{at:?}");
    }
    // No two points face up and down.
    for at in [(5.0, 6.0), (5.0, 4.0), (5.0, 5.6)] {
        assert_eq!(end(&joint, at), at);
    }
}

#[test]
fn an_end_well_inside_a_joint_stands_on_its_point() {
    assert_eq!(end(&[(HALF, UP), (HALF, RIGHT), (HALF, LEFT)], (5.0, 5.3)), MIDDLE);
    assert_eq!(end(&[(HALF, UP)], (5.0, 5.3)), MIDDLE);
}

#[test]
fn an_end_stays_on_the_outline_of_a_shape_with_one_way_or_none_in_the_middle_and_on_the_point_of_a_side() {
    for (points, at) in [
        (vec![(HALF, UP)], (5.0, 6.0)),
        (vec![(HALF, UP)], (3.0, 5.0)),
        (vec![(HALF, NONE)], (5.0, 5.3)),
        (vec![(HALF, NONE)], (3.0, 5.0)),
        (vec![], (3.0, 5.0)),
        // A shape with a point on a side has its ends there.
        (vec![(HALF, RIGHT), (HALF, LEFT), ((0.0, 0.5), RIGHT)], (3.0, 5.0)),
    ] {
        assert_eq!(end(&points, at), at, "{points:?}");
    }
}
