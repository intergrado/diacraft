//! The parts seen from above and from the end: their sections, boxes and ends.

use diacraft_doc::{CellAddr, Owner, SheetRef};

use super::{PARTS, assert_ends, cell, choose, drop_part, ends, near, page, us, user, views_of, write};
use crate::Session;
use crate::draw::Reader;

/// The `Geometry` sections the shape holds, and those of them that are shown, by their places from 0.
fn sections(s: &Session, id: u32) -> (Vec<u32>, Vec<u32>) {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page(s)), id).unwrap());
    let reader = Reader::new(doc);
    let hidden = |ix: u32| CellAddr::in_section("Geometry", Some(ix), "NoShow");
    let held: Vec<u32> = (0..12).filter(|ix| reader.is_set(&sheet, &hidden(*ix))).collect();
    let shown = held.iter().copied().filter(|ix| reader.addr_number(&sheet, &hidden(*ix)) == 0.0).collect();
    (held, shown)
}

/// Each view has two sections and only those of the chosen one are shown; no master has more than six.
#[test]
fn each_view_shows_its_own_two_sections_and_no_others() {
    for (kind, ..) in PARTS {
        let mut s = us();
        let id = drop_part(&mut s, kind);
        let count = if kind == "pipe" { 1 } else { 2 * (views_of(kind).len() as u32 + 1) };
        let (held, shown) = sections(&s, id);
        assert_eq!(held, (0..count).collect::<Vec<_>>(), "{kind}");
        assert!(count <= 6, "{kind}: {count} sections");
        assert_eq!(shown, if kind == "pipe" { vec![0] } else { vec![0, 1] }, "{kind}: from the side");
        for at in 1..=views_of(kind).len() {
            write(&mut s, id, "User.View", &at.to_string());
            let first = 2 * at as u32;
            assert_eq!(sections(&s, id).1, [first, first + 1], "{kind}, view {at}");
        }
    }
}

/// A view a part does not have, as a file may hold it, is drawn from the side.
#[test]
fn a_view_the_part_does_not_have_is_drawn_from_the_side() {
    for kind in ["quarter-bend", "sanitary-tee", "cleanout", "coupling"] {
        let mut s = us();
        let id = drop_part(&mut s, kind);
        let side = (cell(&s, id, "Width"), cell(&s, id, "Height"), ends(&s, id));
        for odd in ["7", "-1", "1.5", &(views_of(kind).len() + 1).to_string()] {
            write(&mut s, id, "User.View", odd);
            near(cell(&s, id, "Width"), side.0, &format!("{kind}, {odd}: across"));
            near(cell(&s, id, "Height"), side.1, &format!("{kind}, {odd}: up"));
            assert_ends(&ends(&s, id), &side.2, &format!("{kind}, {odd}"));
            assert_eq!(sections(&s, id).1.first(), Some(&0), "{kind}, {odd}: the side view is shown");
        }
    }
}

/// The box of each part's views at its default size.
#[test]
fn the_box_follows_the_view() {
    for (kind, at, want) in [
        ("quarter-bend", 1, (6.5285, 3.932)),
        ("quarter-bend", 2, (6.3125, 3.932)),
        ("long-sweep-quarter-bend", 1, (7.5285, 3.932)),
        ("long-sweep-quarter-bend", 2, (7.3125, 3.932)),
        ("vent-quarter-bend", 1, (3.5993, 2.683)),
        ("vent-quarter-bend", 2, (3.4453, 2.683)),
        ("sanitary-tee", 1, (6.5285, 3.932)),
        ("double-sanitary-tee", 1, (9.125, 3.932)),
        ("vent-tee", 1, (3.5993, 2.683)),
        ("test-tee", 1, (5.6535, 3.932)),
        ("combination-wye-eighth-bend", 1, (11.0285, 3.932)),
        ("p-trap", 1, (6.4388, 2.19)),
        ("cleanout", 1, (3.932, 3.932)),
        ("closet-flange", 1, (7.0, 7.0)),
    ] {
        let mut s = us();
        let id = drop_part(&mut s, kind);
        write(&mut s, id, "User.View", &at.to_string());
        near(cell(&s, id, "Width"), want.0, &format!("{kind}, view {at}: across"));
        near(cell(&s, id, "Height"), want.1, &format!("{kind}, view {at}: up"));
        near(cell(&s, id, "LocPinX"), want.0 / 2.0, &format!("{kind}, view {at}: the pin stays in the middle"));
        near(cell(&s, id, "LocPinY"), want.1 / 2.0, &format!("{kind}, view {at}: the pin stays in the middle"));
    }
}

/// Seen from above, an end that looks at the reader or away has no direction and stands at `J`, the others stand on their faces; and a
/// swap mirrors them.
#[test]
fn an_end_that_looks_at_the_reader_has_no_direction() {
    let none = [0.0; 4];
    let arm = |face: f64| [face, 0.0, 1.0, 0.0];
    let bend = |face: f64| vec![arm(face), none];
    let tee = |face: f64| vec![none, none, arm(face)];
    for (kind, at, want) in [
        ("quarter-bend", 1, bend(4.5625)),
        ("quarter-bend", 2, bend(4.5625)),
        ("long-sweep-quarter-bend", 1, bend(5.5625)),
        ("long-sweep-quarter-bend", 2, bend(5.5625)),
        ("vent-quarter-bend", 1, bend(2.257_812_5)),
        ("vent-quarter-bend", 2, bend(2.257_812_5)),
        ("sanitary-tee", 1, tee(4.5625)),
        ("double-sanitary-tee", 1, vec![none, none, arm(4.5625), [-4.5625, 0.0, -1.0, 0.0]]),
        ("vent-tee", 1, tee(2.257_812_5)),
        ("test-tee", 1, vec![none, none]),
        ("combination-wye-eighth-bend", 1, tee(9.0625)),
        ("p-trap", 1, bend(5.343_75)),
        ("cleanout", 1, vec![none]),
        ("closet-flange", 1, vec![none]),
    ] {
        let mut s = us();
        let id = drop_part(&mut s, kind);
        write(&mut s, id, "User.View", &at.to_string());
        assert_ends(&ends(&s, id), &want, &format!("{kind}, view {at}"));
        write(&mut s, id, "User.Swap", "1");
        let mirrored: Vec<[f64; 4]> = want.iter().map(|[x, y, dx, dy]| [-x, *y, -dx, *dy]).collect();
        assert_ends(&ends(&s, id), &mirrored, &format!("{kind}, view {at}, swapped"));
    }
}

/// Seen from above: the arm of a smaller branch is as long as from the side, and its hub is its own.
#[test]
fn a_smaller_branch_seen_from_above_is_as_long_as_from_the_side() {
    let mut s = us();
    let id = drop_part(&mut s, "sanitary-tee");
    choose(&mut s, id, "Branch", "2 in");
    write(&mut s, id, "User.View", "1");
    near(cell(&s, id, "Width"), 5.5988, "across");
    near(cell(&s, id, "Height"), 3.932, "up: the hub of the run");
    assert_ends(&ends(&s, id), &[[0.0; 4], [0.0; 4], [3.6328, 0.0, 1.0, 0.0]], "from above");
    assert_eq!(user(&s, id, "M"), 2.0);
}
