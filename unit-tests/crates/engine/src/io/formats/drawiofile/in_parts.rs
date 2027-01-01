//! A diagram whose page has more to remember than there is room for beside the model is worked out some shapes at a time.

use diacraft_calc::{Scope, commit_scratch_estimate, work};
use diacraft_doc::Document;
use diacraft_mxfile::error::class;
use diacraft_mxfile::{Limits, Read};
use diacraft_sheetxml::model::held_bytes_of;
use diacraft_testkit::mxfile::{counted_file, mxfile, plain_page};

use super::super::room::part_in;
use super::super::{finish_in_room, show_in};

/// What the first page of `doc` is estimated at.
fn memo(doc: &Document) -> u64 {
    commit_scratch_estimate(doc, Scope::Page(doc.pages.get(0).unwrap().id))
}

fn read(source: &str) -> Read {
    let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
    show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
    read
}

/// A page of shapes with a word each that is estimated at `parts` times the least a page is cut into, and at its end 30 right-angle connectors, each from a shape to the one below it, whose jetty is no
/// number: the reader cannot draw their routes, so the finish routes them.
fn diagram(parts: u64) -> Read {
    let labels = 33;
    let each = memo(&read(&counted_file("label", labels)).doc) / u64::try_from(labels).unwrap();
    let shapes = usize::try_from(parts * part_in(0) / each).unwrap();
    let mut cells: String = (0..shapes)
        .map(|i| {
            let place = format!("<mxGeometry x=\"{}\" y=\"{}\" width=\"80\" height=\"40\" as=\"geometry\"/>", i % 100 * 120, i / 100 * 90);
            format!("<mxCell id=\"v{i}\" value=\"Shape {i}\" vertex=\"1\" parent=\"1\">{place}</mxCell>")
        })
        .collect();
    for from in (0..30).map(|i| i * 41) {
        let ends = format!("source=\"v{from}\" target=\"v{}\" style=\"edgeStyle=orthogonalEdgeStyle;jettySize=x;\"", from + 100);
        cells.push_str(&format!("<mxCell id=\"e{from}\" edge=\"1\" parent=\"1\" {ends}><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"));
    }
    read(&mxfile(&[plain_page("P", &cells)]))
}

#[test]
fn a_page_with_more_to_remember_than_there_is_room_for_opens_with_every_value() {
    let read = diagram(4);
    let (model, memo) = (held_bytes_of([&read.doc], u64::MAX), memo(&read.doc));
    let mut free = read.doc.clone();
    let with_room = finish_in_room(&mut free, &read.report, u64::MAX).unwrap();
    assert_eq!((with_room.routed, with_room.values_left), (30, 0));

    let mut tight = read.doc.clone();
    let left = 2 * part_in(0);
    assert!(left < memo, "the page is estimated at {memo} bytes and {left} are left beside the model");
    let finished = finish_in_room(&mut tight, &read.report, model + left).map_err(|refusal| refusal.words).unwrap();
    assert_eq!((finished.routed, finished.left_unrouted, finished.values_left), (30, 0, 0));
    assert_eq!(tight, free);
}

/// Less than a part, or less than the model itself, is too little: the diagram is refused with nothing worked out.
#[test]
fn a_room_with_no_place_for_a_part_refuses_the_diagram_before_any_page_is_worked_out() {
    let read = diagram(2);
    let model = held_bytes_of([&read.doc], u64::MAX);
    for room in [model + part_in(0) / 2, model, model - 1] {
        let mut doc = read.doc.clone();
        work::reset();
        let refusal = finish_in_room(&mut doc, &read.report, room).unwrap_err();
        assert_eq!(refusal.class, class::OUT_OF_MEMORY);
        assert_eq!(refusal.words, "the drawing needs more memory to calculate its values and route its connectors");
        assert_eq!(work::commits(), 0, "{room} bytes, {model} of them for the model");
        assert_eq!(doc, read.doc);
    }
}
