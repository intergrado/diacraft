use super::*;

/// A box `w` by `h` whose middle is at (`x`, `y`).
fn boxed(x: f64, y: f64, w: f64, h: f64) -> Box2 {
    ((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y + h / 2.0))
}

/// A page of `per_inch` drawing units to an inch with the spacing of a new US page.
fn page(per_inch: f64) -> PageLengths {
    let leg = (0.125 * per_inch, 0.125 * per_inch);
    PageLengths { per_inch, leg, pitch: (0.625 * per_inch, 0.625 * per_inch), spacing: None }
}

/// The places gives the begin and the end, at the middles of its two sides, on a page of one drawing inch to an inch on paper.
fn slant_pair(a: Box2, b: Box2) -> Option<(P, P)> {
    slant_sides(a, b, &page(1.0)).map(|sides| (side_middle(a, sides.begin), side_middle(b, sides.end)))
}

#[test]
fn the_census_pair_leaves_the_first_box_by_its_bottom_and_enters_the_second_from_its_left_and_after_the_turn_from_its_right() {
    let (a, b) = (boxed(1.0, 9.0, 2.0, 1.0), boxed(9.25, 1.0625, 2.0, 1.0));
    assert_eq!(slant_pair(a, b), Some(((1.0, 8.5), (8.25, 1.0625))));
    let (a, b) = (boxed(9.59375, 8.65625, 2.0, 1.0), boxed(0.65625, 1.40625, 2.0, 1.0));
    assert_eq!(slant_pair(a, b), Some(((9.59375, 8.15625), (1.65625, 1.40625))));
}

#[test]
fn a_long_low_slant_and_a_tall_one_leave_up_or_down_as_the_census_read_the_low_one() {
    // After the turn: B far to the left and a little lower: A's bottom, B's right side.
    assert_eq!(slant_pair(boxed(6.75, 6.25, 2.0, 1.0), boxed(0.75, 4.75, 2.0, 1.0)), Some(((6.75, 5.75), (1.75, 4.75))));
    // Apart both ways: A's bottom, B's left side.
    assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(6.0, 5.5, 2.0, 1.0)), Some(((2.0, 7.5), (5.0, 5.5))));
    // The same up and to the right.
    assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(10.0, 1.5, 2.0, 1.0)), Some(((0.0, 0.5), (9.0, 1.5))));
    // A tall slant: A's bottom, B's left side.
    assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(3.0, -8.0, 2.0, 1.0)), Some(((0.0, -0.5), (2.0, -8.0))));
}

#[test]
fn boxes_less_than_0_425_in_apart_up_and_down_and_no_less_across_leave_by_the_side_and_others_by_the_top_or_the_bottom() {
    // Half an inch apart up and down, A's bottom; a quarter inch, A's right side and B's top. 0.375 in, A's right side and B's top.
    assert_eq!(slant_pair(boxed(6.75, 6.25, 2.0, 1.0), boxed(0.75, 4.75, 2.0, 1.0)), Some(((6.75, 5.75), (1.75, 4.75))));
    assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(10.0, 6.75, 2.0, 1.0)), Some(((3.0, 8.0), (10.0, 7.25))));
    assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(10.0, 6.625, 2.0, 1.0)), Some(((3.0, 8.0), (10.0, 7.125))));
    // A quarter inch apart up and down and half an inch across: the side.
    assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(4.5, 6.75, 2.0, 1.0)), Some(((3.0, 8.0), (4.5, 7.25))));
    // 0.4375 in apart: the bottom.
    assert_eq!(slant_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(10.0, 6.5625, 2.0, 1.0)), Some(((2.0, 7.5), (9.0, 6.5625))));
    // On each side of the limit for two boxes of 2 by 1, up and down and then across.
    let a = boxed(0.0, 0.0, 2.0, 1.0);
    let leaves_by_the_side = |across: f64, up: f64| slant_pair(a, boxed(2.0 + across, 1.0 + up, 2.0, 1.0)).unwrap().0 == (1.0, 0.0);
    assert_eq!([0.42, 0.43].map(|up| leaves_by_the_side(3.0, up)), [true, false]);
    assert_eq!([0.42, 0.43].map(|across| leaves_by_the_side(across, 0.1)), [false, true]);
    // An eighth apart up and down and touching across: the bottom.
    assert_eq!(slant_pair(a, boxed(2.0, -1.125, 2.0, 1.0)), Some(((0.0, -0.5), (1.0, -1.125))));
}

#[test]
fn boxes_close_together_on_both_axes_leave_by_the_top_or_the_bottom() {
    let a = boxed(0.0, 0.0, 2.0, 1.0);
    // 0.2 in apart across and 0.1 in up and down, toward each corner of the page.
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let b = boxed(2.2 * x, 1.1 * y, 2.0, 1.0);
        let (begin, end) = slant_pair(a, b).unwrap();
        let near = |at: P, want: P| (at.0 - want.0).abs() < 1.0e-9 && (at.1 - want.1).abs() < 1.0e-9;
        assert!(near(begin, (0.0, 0.5 * y)) && near(end, (1.2 * x, 1.1 * y)), "b toward ({x}, {y}): {begin:?} to {end:?}");
    }
    assert_eq!(slant_pair(a, boxed(2.25, -1.125, 2.0, 1.0)), Some(((0.0, -0.5), (1.25, -1.125))));
    assert_eq!(slant_pair(a, boxed(2.125, -1.25, 2.0, 1.0)), Some(((0.0, -0.5), (1.125, -1.25))));
}

#[test]
fn boxes_that_touch_up_and_down_leave_by_the_side_as_the_census_read_them_and_boxes_that_touch_across_up_or_down() {
    // A's bottom and B's top at y 7.5. From A to B: A's right side, B's top; from B to A: B's left side, A's bottom.
    let (a, b) = (boxed(2.0, 8.0, 2.0, 1.0), boxed(9.0, 7.0, 2.0, 1.0));
    assert_eq!(slant_pair(a, b), Some(((3.0, 8.0), (9.0, 7.5))));
    assert_eq!(slant_pair(b, a), Some(((8.0, 7.0), (2.0, 7.5))));
    // A's right side and B's left at x 1, B far below: A's bottom, B's left side.
    assert_eq!(slant_pair(boxed(0.0, 0.0, 2.0, 1.0), boxed(2.0, -6.0, 2.0, 1.0)), Some(((0.0, -0.5), (1.0, -6.0))));
}

#[test]
fn each_quarter_of_the_page_takes_the_sides_that_face_it() {
    let a = boxed(0.0, 0.0, 2.0, 2.0);
    for (x, y, begin, end) in [
        (6.0, 4.0, (0.0, 1.0), (5.0, 4.0)),
        (-6.0, 4.0, (0.0, 1.0), (-5.0, 4.0)),
        (-6.0, -4.0, (0.0, -1.0), (-5.0, -4.0)),
        (6.0, -4.0, (0.0, -1.0), (5.0, -4.0)),
        (4.0, 6.0, (0.0, 1.0), (3.0, 6.0)),
        (-4.0, -6.0, (0.0, -1.0), (-3.0, -6.0)),
    ] {
        assert_eq!(slant_pair(a, boxed(x, y, 2.0, 2.0)), Some((begin, end)), "b at ({x}, {y})");
    }
}

#[test]
fn middles_as_near_across_as_up_and_down_leave_by_the_top_or_the_bottom() {
    let a = boxed(0.0, 0.0, 2.0, 2.0);
    assert_eq!(slant_pair(a, boxed(5.0, 5.0, 2.0, 2.0)), Some(((0.0, 1.0), (4.0, 5.0))));
    assert_eq!(slant_pair(a, boxed(-5.0, -5.0, 2.0, 2.0)), Some(((0.0, -1.0), (-4.0, -5.0))));
}

#[test]
fn boxes_that_share_a_stretch_of_either_axis_or_touch_at_a_corner_are_left_to_the_other_rules() {
    let a = boxed(0.0, 0.0, 2.0, 1.0);
    // Level, in line, overlapping across by a little, sharing a little up and down, touching at a corner, and overlapping.
    for b in [
        boxed(5.0, 0.0, 2.0, 1.0),
        boxed(0.0, -6.0, 2.0, 1.0),
        boxed(1.5, -6.0, 2.0, 1.0),
        boxed(6.0, 0.9, 2.0, 1.0),
        boxed(2.0, -1.0, 2.0, 1.0),
        boxed(1.0, 0.5, 2.0, 1.0),
    ] {
        assert_eq!(slant_pair(a, b), None, "{b:?}");
    }
    assert_eq!(slant_pair(a, ((f64::NAN, 0.0), (1.0, 1.0))), None);
}

#[test]
fn boxes_that_share_a_stretch_of_one_axis_are_joined_through_its_middle_as_the_census_read_it() {
    assert_eq!(shared_pair(boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.5, 2.0, 1.0)), Some(((4.0, 6.25), (5.0, 6.25))));
    assert_eq!(shared_pair(boxed(4.25, 7.25, 2.0, 1.0), boxed(4.75, 5.25, 2.0, 1.0)), Some(((4.5, 6.75), (4.5, 5.75))));
    // The other way round, and the mirrors.
    assert_eq!(shared_pair(boxed(6.0, 6.5, 2.0, 1.0), boxed(3.0, 6.0, 2.0, 1.0)), Some(((5.0, 6.25), (4.0, 6.25))));
    assert_eq!(shared_pair(boxed(4.75, 5.25, 2.0, 1.0), boxed(4.25, 7.25, 2.0, 1.0)), Some(((4.5, 5.75), (4.5, 6.75))));
    // Boxes in line share a whole side: the middles of the facing sides.
    assert_eq!(shared_pair(boxed(2.0, 8.0, 2.0, 1.0), boxed(5.0, 8.0, 2.0, 1.0)), Some(((3.0, 8.0), (4.0, 8.0))));
    // A small box beside a large one: the middle of the small one's side.
    assert_eq!(shared_pair(boxed(0.0, 0.0, 4.0, 4.0), boxed(5.0, 1.0, 2.0, 1.0)), Some(((2.0, 1.0), (4.0, 1.0))));
}

#[test]
fn boxes_apart_on_both_axes_or_overlapping_or_touching_are_no_shared_pair() {
    let a = boxed(0.0, 0.0, 2.0, 1.0);
    for b in [boxed(5.0, -3.0, 2.0, 1.0), boxed(1.0, 0.2, 2.0, 1.0), boxed(2.0, 0.0, 2.0, 1.0), boxed(4.0, 1.0, 2.0, 1.0)] {
        assert_eq!(shared_pair(a, b), None, "{b:?}");
    }
    assert_eq!(shared_pair(a, ((f64::NAN, 0.0), (1.0, 1.0))), None);
}

/// The sides picked for `a` and `b`, a shape with points each way round: from `a` to `b`, and from `b` to `a` with the two sides swapped back.
fn picked(a: Box2, b: Box2) -> Sides {
    let sides = share_sides(a, b, [true, true]).unwrap();
    for points in [[true, false], [false, true]] {
        assert_eq!(share_sides(a, b, points), Some(sides), "one shape with points is enough");
    }
    assert_eq!(share_sides(b, a, [true, true]), Some(Sides { begin: sides.end, end: sides.begin, joint: sides.joint }), "{a:?} {b:?} the other way");
    sides
}

/// `b` with x and y changed over.
fn turned((lo, hi): Box2) -> Box2 {
    ((lo.1, lo.0), (hi.1, hi.0))
}

/// `way` with x and y changed over.
fn turned_way(way: Dir) -> Dir {
    match way {
        Dir::Right => Dir::Up,
        Dir::Up => Dir::Right,
        Dir::Left => Dir::Down,
        Dir::Down => Dir::Left,
    }
}

#[test]
fn boxes_with_points_that_share_a_stretch_are_joined_by_the_sides_that_face_each_other() {
    // The box above or below, its middle past the lower box's side, over the box, and level with the other's.
    let low = boxed(3.9, 3.0, 2.25, 1.5);
    let wide = boxed(2.0, 6.0, 3.0, 1.0);
    for (a, b, begin, joint) in [
        (low, boxed(5.85, 6.5, 2.25, 1.5), Dir::Up, Joint::Z),
        (low, boxed(5.85, -0.5, 2.25, 1.5), Dir::Down, Joint::Z),
        (low, boxed(4.5, 6.5, 2.25, 1.5), Dir::Up, Joint::Z),
        (low, boxed(3.9, 6.5, 1.0, 1.0), Dir::Up, Joint::InLine),
        (wide, boxed(3.2, 3.0, 1.0, 1.0), Dir::Down, Joint::Z),
    ] {
        assert_eq!(picked(a, b), Sides { begin, end: begin.opposite(), joint }, "{a:?} {b:?}");
        let begin = turned_way(begin);
        assert_eq!(picked(turned(a), turned(b)), Sides { begin, end: begin.opposite(), joint }, "{a:?} {b:?} with x and y changed over");
    }
}

#[test]
fn middles_a_rounding_apart_line_up() {
    let a = boxed(2.0, 6.0, 2.0, 1.0);
    assert_eq!(picked(a, boxed(2.0 + 1.0e-12, 3.0, 2.0, 1.0)).joint, Joint::InLine);
    assert_eq!(picked(a, boxed(2.0 + 1.0e-4, 3.0, 2.0, 1.0)).joint, Joint::Z);
}

#[test]
fn two_shapes_with_no_point_keep_the_straight_leg_and_other_boxes_are_not_the_rules() {
    let a = boxed(2.0, 6.0, 2.0, 1.0);
    let sides = |b, points| share_sides(a, b, points);
    assert_eq!(sides(boxed(3.5, 3.0, 2.0, 1.0), [false, false]), Some(Sides { begin: Dir::Down, end: Dir::Up, joint: Joint::Stretch }));
    assert_eq!(sides(boxed(5.5, 5.5, 2.0, 1.0), [false, false]), Some(Sides { begin: Dir::Right, end: Dir::Left, joint: Joint::Stretch }));
    // On a slant, touching at a side, overlapping, and no number.
    let no_number = ((1.0, f64::NAN), (3.0, 1.0));
    for b in [boxed(6.0, 3.0, 2.0, 1.0), boxed(4.0, 6.0, 2.0, 1.0), boxed(2.5, 6.2, 2.0, 1.0), no_number] {
        assert_eq!(sides(b, [true, true]), None, "{b:?}");
    }
}

#[test]
fn a_box_square_to_the_page_is_its_corners_box_and_a_slanted_one_or_a_line_is_none() {
    assert_eq!(square_box([(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]), Some(((0.0, 0.0), (2.0, 1.0))));
    // A quarter turn: the corners in another order, and a rounding error of a turn.
    assert_eq!(square_box([(2.0, 0.0), (2.0, 2.0), (1.0, 2.0), (1.0, 1.0e-12)]), Some(((1.0, 0.0), (2.0, 2.0))));
    assert_eq!(square_box([(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)]), None, "turned an eighth");
    assert_eq!(square_box([(0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (0.0, 0.0)]), None, "no height");
    assert_eq!(square_box([(0.0, 0.0), (f64::INFINITY, 0.0), (2.0, 1.0), (0.0, 1.0)]), None);
}
