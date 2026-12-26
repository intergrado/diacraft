//! Kani harness of the sides that picks for two boxes that share a stretch of one axis.

use super::{Box2, Dir, Joint, P, Sides, share_sides, side_middle};

/// A box with its corners on eighths of an inch, at most 16 in from the origin, wider and taller than 0.
fn any_box() -> Box2 {
    let at = || f64::from(kani::any::<i8>()) / 8.0;
    let (lo, hi) = ((at(), at()), (at(), at()));
    kani::assume(lo.0 < hi.0 && lo.1 < hi.1);
    (lo, hi)
}

/// Whether `to` lies ahead of `from` along `way`.
fn ahead(from: P, way: Dir, to: P) -> bool {
    match way {
        Dir::Right => to.0 > from.0,
        Dir::Up => to.1 > from.1,
        Dir::Left => to.0 < from.0,
        Dir::Down => to.1 < from.1,
    }
}

/// For any two boxes on eighths of an inch that share a stretch of one axis, the two sides [`share_sides`] picks **face each other**, each with the other ahead of it, or
/// **meet in one bend** whose corner lies ahead of both ends, so that neither leg is of no length and neither goes back over its box. One straight leg through the stretch is
/// picked for two shapes with no connection point and no others, and the connector drawn the other way takes the same two sides.
#[kani::proof]
fn the_two_sides_face_each_other_or_meet_in_one_bend_ahead_of_both() {
    let (a, b) = (any_box(), any_box());
    let points: [bool; 2] = kani::any();
    let Some(sides) = share_sides(a, b, points) else { return };
    let (begin, end) = (side_middle(a, sides.begin), side_middle(b, sides.end));
    if sides.joint == Joint::Bend {
        assert!(sides.begin.horizontal() != sides.end.horizontal());
        let corner = if sides.begin.horizontal() { (end.0, begin.1) } else { (begin.0, end.1) };
        assert!(ahead(begin, sides.begin, corner) && ahead(end, sides.end, corner));
    } else {
        assert!(sides.end == sides.begin.opposite());
        assert!(ahead(begin, sides.begin, end) && ahead(end, sides.end, begin));
    }
    assert!((sides.joint == Joint::Stretch) == (points == [false, false]));
    assert!(share_sides(b, a, [points[1], points[0]]) == Some(Sides { begin: sides.end, end: sides.begin, joint: sides.joint }));
}
