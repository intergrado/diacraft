//! A group whose edge is a few billionths of an inch off its members. A group whose frame is the box of its members within a millionth of an inch is written with no
//! frame of its own, and a read measures each member from the corner of that box: a member's place comes back off by as much, and the drawing is saved all the same.
//!
//! A member's place is compared only where DiaCraft's data carries it: where the cells of its frame do not agree to the last place, as in a file that rounds its
//! numbers. Each drawing here holds such members.

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{Document, Shape};

use super::super::{Trip, cells, drawing, lines, shape};

/// The cells that say where a shape is.
const PLACES: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

/// The offsets tried: from just past what two numbers may differ by to just under what a group's frame may be off its members' box.
const OFFSETS: [f64; 3] = [2e-9, 1e-7, 9e-7];

/// The cells of a frame `w` by `h` whose pin is at its middle, at (`x`, `y`).
fn frame((x, y): (f64, f64), (w, h): (f64, f64)) -> String {
    cells(&[
        ("PinX", x, ""),
        ("PinY", y, ""),
        ("Width", w, ""),
        ("Height", h, ""),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", h / 2.0, "Height*0.5"),
    ])
}

/// A rectangle of the size given whose middle is at `at`, with the cells `more`.
fn member(id: u32, at: (f64, f64), (w, h): (f64, f64), more: &[(&str, f64, &str)]) -> String {
    let outline = lines(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)]);
    shape(id, r#"Type="Shape""#, &format!("{}{}{outline}", frame(at, (w, h)), cells(more)))
}

/// A rectangle 1 by 0.5 whose sides and local pin are kept a billionth of an inch off each other, as a file that rounds its numbers holds them: DiaCraft's data then
/// carries where it is.
fn rounded(id: u32, at: (f64, f64)) -> String {
    let (w, h) = (1.000_000_001, 0.500_000_001);
    let outline = lines(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)]);
    let pins = cells(&[("LocPinX", 0.500_000_001, "Width*0.5"), ("LocPinY", 0.250_000_001, "Height*0.5")]);
    let sizes = cells(&[("PinX", at.0, ""), ("PinY", at.1, ""), ("Width", w, ""), ("Height", h, "")]);
    shape(id, r#"Type="Shape""#, &format!("{sizes}{pins}{outline}"))
}

/// A group of the size given whose middle is at `at`, holding `members`.
fn group(id: u32, at: (f64, f64), size: (f64, f64), members: &str) -> String {
    shape(id, r#"Type="Group""#, &format!("{}<Shapes>{members}</Shapes>", frame(at, size)))
}

/// A line with two ends, from `begin` to `end`.
fn line(id: u32, begin: (f64, f64), end: (f64, f64)) -> String {
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    let length = dx.hypot(dy);
    let ends = cells(&[
        ("BeginX", begin.0, ""),
        ("BeginY", begin.1, ""),
        ("EndX", end.0, ""),
        ("EndY", end.1, ""),
        ("PinX", (begin.0 + end.0) / 2.0, ""),
        ("PinY", (begin.1 + end.1) / 2.0, ""),
        ("Width", length, ""),
        ("Height", 0.0, ""),
        ("LocPinX", length / 2.0, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
        ("Angle", dy.atan2(dx), ""),
    ]);
    shape(id, r#"Type="Shape""#, &format!("{ends}{}", lines(&[(0.0, 0.0), (length, 0.0)])))
}

/// A group 4 by 2 that holds `first` beside a box at its right and top and a rounded one inside it.
fn beside(first: &str) -> Vec<u8> {
    let others = format!("{}{}", member(4, (3.0, 1.75), (2.0, 0.5), &[]), rounded(5, (3.0, 0.5)));
    drawing(&group(1, (4.0, 4.0), (4.0, 2.0), &format!("{first}{others}")))
}

/// Every shape of the drawing, members of groups at any depth.
fn all(doc: &Document) -> Vec<&Shape> {
    let mut left: Vec<&Shape> = doc.pages.iter().flat_map(|page| page.shapes.iter().map(|shape| &**shape)).collect();
    let mut found = Vec::new();
    while let Some(shape) = left.pop() {
        left.extend(shape.children.iter().map(|child| &**child));
        found.push(shape);
    }
    found
}

/// The drawing of `bytes` is saved, each shape comes back with its places within `off` inches, and it is saved again as it is and after an edit. The classes the check
/// after the save found to differ: a place that came back off is one of its shapes' geometry.
fn comes_back(bytes: &[u8], off: f64, what: &str) -> Vec<String> {
    let trip = Trip::try_of(bytes).unwrap_or_else(|words| panic!("{what}: {words}"));
    let after = trip.after();
    for before in all(&trip.before) {
        let back = all(&after).into_iter().find(|shape| shape.id == before.id).unwrap_or_else(|| panic!("{what}: shape {}", before.id));
        for name in PLACES {
            let number = |shape: &Shape| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
            let (was, is) = (number(before), number(back));
            let near = was.zip(is).is_some_and(|(was, is)| (was - is).abs() <= off);
            assert!(near || was == is, "{what}: {name} of shape {} was {was:?} and came back {is:?}", before.id);
        }
    }
    let classes = trip.classes();
    assert!(classes.iter().all(|class| class == "geometry"), "{what}: {}", trip.said["checked"]);
    trip.saves_again();
    classes
}

#[test]
fn a_group_whose_edge_is_a_few_billionths_of_an_inch_off_a_member_is_saved_as_an_opendocument_drawing() {
    for d in OFFSETS.into_iter().flat_map(|d| [d, -d]) {
        let left = beside(&member(2, (1.0 - d, 0.5), (2.0, 1.0), &[]));
        let bottom = beside(&member(2, (1.0, 0.5 - d), (2.0, 1.0), &[]));
        let right = beside(&(member(2, (1.0, 0.5), (2.0, 1.0), &[]) + &member(6, (3.0 + d, 1.0), (2.0, 2.0), &[])));
        let top = beside(&(member(2, (1.0, 0.5), (2.0, 1.0), &[]) + &member(6, (3.0, 1.0 + d), (2.0, 2.0), &[])));
        for (bytes, edge) in [(left, "left"), (bottom, "bottom"), (right, "right"), (top, "top")] {
            comes_back(&bytes, 1e-6, &format!("{edge} off by {d:e}"));
        }
    }
}

#[test]
fn a_turned_or_mirrored_member_and_a_line_off_a_groups_edge_are_saved_as_an_opendocument_drawing() {
    for d in OFFSETS {
        let turned = beside(&member(2, (0.5 - d, 1.0), (2.0, 1.0), &[("Angle", FRAC_PI_2, "")]));
        let mirrored = beside(&member(2, (1.0 - d, 0.5 - d), (2.0, 1.0), &[("FlipX", 1.0, ""), ("FlipY", 1.0, "")]));
        let a_line = beside(&line(2, (-d, -d), (1.5, 1.25)));
        for (bytes, kind) in [(turned, "turned"), (mirrored, "mirrored"), (a_line, "a line")] {
            comes_back(&bytes, 1e-6, &format!("{kind}, off by {d:e}"));
        }
    }
}

#[test]
fn groups_in_groups_whose_edges_are_off_their_members_are_saved_as_an_opendocument_drawing() {
    let d = 9e-7;
    // Three groups, one in another, whose left and bottom edges are one, and the innermost member past them.
    let inner = member(7, (0.5 - d, 0.25 - d), (1.0, 0.5), &[]) + &member(8, (1.5, 0.75), (1.0, 0.5), &[]) + &rounded(11, (1.0, 0.5));
    let middle = group(6, (1.0, 0.5), (2.0, 1.0), &inner) + &member(9, (2.5, 0.25), (1.0, 0.5), &[]) + &rounded(12, (2.5, 0.75));
    let outer = group(3, (1.5, 0.5), (3.0, 1.0), &middle) + &member(10, (3.5, 1.75), (1.0, 0.5), &[]) + &rounded(13, (1.0, 1.5));
    comes_back(&drawing(&group(1, (4.0, 4.0), (4.0, 2.0), &outer)), 2e-6, "three groups");
    // The inner group's edge is off one way and the outer group's the other way: the inner group's own place is off by the sum.
    let members = member(4, (0.5 - d, 0.5), (1.0, 1.0), &[]) + &member(5, (1.5, 0.5), (1.0, 1.0), &[]) + &rounded(7, (1.0, 0.5));
    let inner = group(3, (3.0, 0.5), (2.0, 1.0), &members);
    let outer = member(2, (1.0 + d, 1.5), (2.0, 1.0), &[]) + &inner + &rounded(6, (1.0, 0.5));
    comes_back(&drawing(&group(1, (4.0, 4.0), (4.0, 2.0), &outer)), 2e-6, "two groups, off both ways");
}

#[test]
fn a_member_a_hundred_thousandth_of_an_inch_past_its_group_keeps_its_place_exactly() {
    let classes = comes_back(&beside(&member(2, (1.0 - 1e-5, 0.5), (2.0, 1.0), &[])), 1e-9, "past the tolerance");
    assert_eq!(classes, Vec::<String>::new());
}
