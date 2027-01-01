//! Kani harness of the sides that picks for two boxes that share a stretch of one axis, and the boxes that the harnesses of this folder take.

use super::{Box2, Dir, Joint, P, Sides, share_sides, side_middle};

/// The left, the bottom, the right and the top of a box in eighths of an inch.
pub(super) type Eighths = (i32, i32, i32, i32);

/// A box with its corners on eighths of an inch, at most `most` eighths from the origin, a power of two up to 128. It is wider and taller than 0.
pub(super) fn any_box_in_eighths(most: i32) -> Eighths {
    let at = || (i32::from(kani::any::<u8>()) & (2 * most - 1)) - most;
    let (left, bottom, right, top) = (at(), at(), at(), at());
    kani::assume(left < right && bottom < top);
    (left, bottom, right, top)
}

/// The box in drawing units.
pub(super) fn in_units((left, bottom, right, top): Eighths) -> Box2 {
    let units = |v: i32| f64::from(v) / 8.0;
    ((units(left), units(bottom)), (units(right), units(top)))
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

/// For any two boxes on eighths of an inch that share a stretch of one axis, the two sides [`share_sides`] picks **face each other**, each with the other ahead of it. One straight leg
/// through the stretch is picked for two shapes with no connection point and no others, and a bend never.
#[kani::proof]
fn the_two_sides_face_each_other() {
    let (a, b) = (in_units(any_box_in_eighths(128)), in_units(any_box_in_eighths(128)));
    let points: [bool; 2] = kani::any();
    let Some(sides) = share_sides(a, b, points) else { return };
    let (begin, end) = (side_middle(a, sides.begin), side_middle(b, sides.end));
    assert!(sides.end == sides.begin.opposite());
    assert!(ahead(begin, sides.begin, end) && ahead(end, sides.end, begin));
    assert!((sides.joint == Joint::Stretch) == (points == [false, false]));
    assert!(matches!(sides.joint, Joint::Stretch | Joint::InLine | Joint::Z));
}

/// The connector drawn the other way takes the same two sides and the same line between them. For boxes within 2 in of the origin.
#[kani::proof]
fn a_connector_drawn_the_other_way_takes_the_same_two_sides() {
    let (a, b) = (in_units(any_box_in_eighths(16)), in_units(any_box_in_eighths(16)));
    let points: [bool; 2] = kani::any();
    let turned = share_sides(b, a, [points[1], points[0]]).map(|sides| Sides { begin: sides.end, end: sides.begin, joint: sides.joint });
    assert!(share_sides(a, b, points) == turned);
    kani::cover!(turned.is_some(), "two boxes side by side");
}
