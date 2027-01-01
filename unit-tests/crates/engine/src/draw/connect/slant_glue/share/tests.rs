use kurbo::BezPath;

use super::*;

/// A box 2 by 1 with its lower left corner at (4, 5).
const BOX: Box2 = ((4.0, 5.0), (6.0, 6.0));

/// The closed outline through `corners`.
fn closed(corners: &[P]) -> Vec<BezPath> {
    let mut path = BezPath::new();
    path.move_to(corners[0]);
    corners[1..].iter().for_each(|corner| path.line_to(*corner));
    path.close_path();
    vec![path]
}

#[test]
fn an_end_on_a_shape_with_no_point_stands_at_the_middle_of_a_side_the_shape_draws_there() {
    let diamond = closed(&[(5.0, 5.0), (6.0, 5.5), (5.0, 6.0), (4.0, 5.5)]);
    let triangle = closed(&[(4.0, 5.0), (6.0, 5.0), (5.0, 6.0)]);
    for side in [Dir::Right, Dir::Up, Dir::Left, Dir::Down] {
        let middle = Spot::At(vec![side_middle(BOX, side)]);
        assert_eq!(drawn_at_the_middle(BOX, side, Edge::Box), middle, "a box, {side:?}");
        assert_eq!(drawn_at_the_middle(BOX, side, Edge::Paths(&diamond)), middle, "a diamond, {side:?}");
        // The triangle's slopes are a quarter of its width inside its box at half its height.
        let drawn = !side.horizontal();
        assert_eq!(drawn_at_the_middle(BOX, side, Edge::Paths(&triangle)), if drawn { middle } else { Spot::NotDrawn }, "a triangle, {side:?}");
    }
}

#[test]
fn ends_on_sides_whose_middles_line_up_are_put_on_one_line_and_others_stay() {
    let upright = Sides { begin: Dir::Up, end: Dir::Down, joint: Joint::InLine };
    let (a, b) = lined_up(&upright, (5.0, 6.0), (5.0001, 9.0));
    assert!(a.0 == b.0 && (a.0 - 5.00005).abs() < 1.0e-9 && (a.1, b.1) == (6.0, 9.0), "{a:?} {b:?}");
    let level = Sides { begin: Dir::Left, end: Dir::Right, joint: Joint::InLine };
    let (a, b) = lined_up(&level, (4.0, 5.0), (1.0, 5.0001));
    assert!(a.1 == b.1 && (a.0, b.0) == (4.0, 1.0), "{a:?} {b:?}");
    // Two points that stand apart across the line keep their places.
    assert_eq!(lined_up(&level, (4.0, 5.0), (1.0, 5.5)), ((4.0, 5.0), (1.0, 5.5)));
    let z = Sides { joint: Joint::Z, ..upright };
    assert_eq!(lined_up(&z, (5.0, 6.0), (5.5, 9.0)), ((5.0, 6.0), (5.5, 9.0)));
}
