use kurbo::BezPath;

use super::*;

/// A box 2 by 1 with its lower left corner at (4, 5).
const BOX: Box2 = ((4.0, 5.0), (6.0, 6.0));

fn point_at(index: u32, (x, y): P) -> ConnectionPoint {
    ConnectionPoint { index, x, y, dir_x: 0.0, dir_y: 0.0 }
}

/// The closed outline through `corners`.
fn closed(corners: &[P]) -> Vec<BezPath> {
    let mut path = BezPath::new();
    path.move_to(corners[0]);
    corners[1..].iter().for_each(|corner| path.line_to(*corner));
    path.close_path();
    vec![path]
}

#[test]
fn an_end_stands_on_the_point_at_the_middle_of_its_side_and_a_shape_with_points_elsewhere_has_none_there() {
    // A point a little off the middle is the place, as it is for every end on a point.
    let points = [point_at(0, (6.0, 5.5)), point_at(1, (5.00005, 6.0)), point_at(2, (5.0, 5.5))];
    assert_eq!(spot(BOX, Dir::Right, &points, Edge::Box), Spot::At((6.0, 5.5)));
    assert_eq!(spot(BOX, Dir::Up, &points, Edge::Box), Spot::At((5.00005, 6.0)));
    assert_eq!(spot(BOX, Dir::Left, &points, Edge::Box), Spot::NoPoint);
}

#[test]
fn an_end_on_a_shape_with_no_point_stands_at_the_middle_of_a_side_the_shape_draws_there() {
    let diamond = closed(&[(5.0, 5.0), (6.0, 5.5), (5.0, 6.0), (4.0, 5.5)]);
    let triangle = closed(&[(4.0, 5.0), (6.0, 5.0), (5.0, 6.0)]);
    for side in [Dir::Right, Dir::Up, Dir::Left, Dir::Down] {
        let middle = Spot::At(side_middle(BOX, side));
        assert_eq!(spot(BOX, side, &[], Edge::Box), middle, "a box, {side:?}");
        assert_eq!(spot(BOX, side, &[], Edge::Paths(&diamond)), middle, "a diamond, {side:?}");
        // The triangle's slopes are a quarter of its width inside its box at half its height.
        let drawn = !side.horizontal();
        assert_eq!(spot(BOX, side, &[], Edge::Paths(&triangle)), if drawn { middle } else { Spot::NotDrawn }, "a triangle, {side:?}");
    }
}

#[test]
fn ends_on_sides_whose_middles_line_up_are_put_on_one_line_and_others_stay() {
    let upright = Sides { begin: Dir::Up, end: Dir::Down, joint: Joint::InLine };
    assert_eq!(lined_up(&upright, (5.0, 6.0), (5.5, 9.0)), ((5.25, 6.0), (5.25, 9.0)));
    let level = Sides { begin: Dir::Left, end: Dir::Right, joint: Joint::InLine };
    assert_eq!(lined_up(&level, (4.0, 5.0), (1.0, 5.5)), ((4.0, 5.25), (1.0, 5.25)));
    let z = Sides { joint: Joint::Z, ..upright };
    assert_eq!(lined_up(&z, (5.0, 6.0), (5.5, 9.0)), ((5.0, 6.0), (5.5, 9.0)));
}
