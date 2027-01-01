use diacraft_doc::{Owner, ShapeRef};

use super::super::refresh;
use super::*;
use crate::draw::connectors::{End, attach_connector_above, write_route};
use crate::draw::rows::{Seg, rows};

/// The level line of the tables, and two upright lines that cross it nearer to one another than a jump's chord (two thirds of 0.125 inch), so that it takes one jump over both.
const LEVEL: (P, P) = ((1.0, 2.0), (5.0, 2.0));
const FIRST: (P, P) = ((3.0, 1.0), (3.0, 5.0));
const SECOND: (P, P) = ((3.05, 1.0), (3.05, 5.0));

/// A page of the connectors `lines`, each straight from one point to the other, drawn in their order and their jumps made. → the page and the `ID` of each.
fn page(lines: &[(P, P)]) -> (Document, Vec<u32>) {
    let mut doc = Document::new_blank();
    let mut ids = Vec::new();
    for (place, &(from, to)) in (0_u32..).zip(lines) {
        ids.push(attach_connector_above(&mut doc, 1, &End::Point { x: from.0, y: from.1 }, &End::Point { x: to.0, y: to.1 }, 0).unwrap().id);
        let pose = Reader::new(&doc).pose(&SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![place] }));
        write_route(&mut doc, 1, &[place], rows(&[Seg::Move(pose.down(from)), Seg::Line(pose.down(to))], false), &None).unwrap();
    }
    let before = doc.clone();
    refresh(&mut doc, &before, 1, &[], true).unwrap();
    (doc, ids)
}

/// What the jumps of the page's connectors go over.
fn found(doc: &Document) -> HashMap<u32, Jumped> {
    crossed_jumps(doc, &Reader::new(doc), 1).jumped
}

#[test]
fn a_jump_over_two_lines_one_drawn_before_and_one_after_it_goes_over_both() {
    let (doc, ids) = page(&[FIRST, LEVEL, SECOND]);
    assert_eq!(found(&doc), HashMap::from([(ids[1], Jumped { earlier: true, later: true, upright: false })]));
}

#[test]
fn a_jump_over_two_lines_drawn_after_it_goes_over_no_earlier_one_and_a_line_that_only_touches_its_end_is_not_one() {
    // The line drawn first starts where the jump ends, half a chord past the second crossing, and goes up from there.
    let end = SECOND.0.0 + 0.125 * (2.0 / 3.0) / 2.0;
    let (doc, ids) = page(&[((end, 2.0), (end, 4.0)), LEVEL, FIRST, SECOND]);
    assert_eq!(found(&doc), HashMap::from([(ids[1], Jumped { earlier: false, later: true, upright: false })]));
}
