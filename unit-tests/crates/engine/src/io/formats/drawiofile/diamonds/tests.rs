use diacraft_mxfile::{Limits, Read};

use super::*;

/// A page of two free connectors: one with a filled diamond at its end, one with one at each end.
fn read_two() -> Read {
    let edge = |id: &str, style: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"40\" y=\"{y}\" as=\"sourcePoint\"/><mxPoint x=\"240\" y=\"{y}\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        )
    };
    let xml = format!(
        "<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{}{}</root></mxGraphModel>",
        edge("a", "endArrow=diamond;endFill=1;", 40),
        edge("b", "startArrow=diamondThin;endArrow=diamond;", 80),
    );
    diacraft_mxfile::read(xml.as_bytes(), &Limits::default()).unwrap()
}

fn number(doc: &Document, at: usize, name: &str) -> Option<f64> {
    let shape = doc.pages.iter().next().unwrap().shapes.get(at).unwrap();
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn counted(report: &Report) -> u64 {
    report.warnings.get(warn::ARROW_APPROXIMATED).map_or(0, |noted| noted.count)
}

#[test]
fn the_reader_lists_each_filled_end_and_counts_it_until_it_is_drawn() {
    let read = read_two();
    let ends: Vec<(u32, bool)> = read.report.filled_ends.iter().map(|end| (end.id, end.begin)).collect();
    let ids: Vec<u32> = read.doc.pages.iter().next().unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ends, [(ids[0], false), (ids[1], true), (ids[1], false)]);
    assert_eq!(counted(&read.report), 3);
    assert_eq!(number(&read.doc, 0, "EndArrow"), Some(22.0));
}

#[test]
fn every_listed_end_gets_the_master_once_and_leaves_the_count() {
    let Read { mut doc, mut report } = read_two();
    draw_filled_ends(&mut doc, &mut report, u64::MAX);
    assert_eq!([number(&doc, 0, "EndArrow"), number(&doc, 1, "BeginArrow"), number(&doc, 1, "EndArrow")], [Some(254.0); 3]);
    assert_eq!(doc.masters.len(), 1);
    assert_eq!(counted(&report), 0);
    assert!(!report.warnings.contains_key(warn::ARROW_APPROXIMATED));
}

#[test]
fn an_open_with_no_room_for_the_master_keeps_the_hollow_diamond_and_the_count() {
    let Read { mut doc, mut report } = read_two();
    let held = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX);
    draw_filled_ends(&mut doc, &mut report, held);
    assert_eq!([number(&doc, 0, "EndArrow"), number(&doc, 1, "BeginArrow")], [Some(22.0); 2]);
    assert!(doc.masters.is_empty());
    assert_eq!(counted(&report), 3);
}
