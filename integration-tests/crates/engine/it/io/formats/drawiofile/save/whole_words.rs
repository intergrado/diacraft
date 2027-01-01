//! A draw.io label whose words stay whole, saved and opened again: as `.drawio` it is the label it was, and
//! through each of DiaCraft's own formats the row goes along.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::{Value, json};

use crate::io::formats::drawiofile::drawio_save_shapes::{cell, key_of, reopen, save, style_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The keys of a label's place, which no save may change.
const KEPT: [&str; 7] = ["whiteSpace", "align", "verticalAlign", "spacingLeft", "spacingRight", "spacingTop", "spacingBottom"];

/// The styles of the boxes of [`drawing`], each 60 by 60 px and labelled `Data entry Applications`, whose last word is wider than the box.
const STYLES: [&str; 5] = [
    "whiteSpace=wrap;html=1;align=center;",
    "whiteSpace=wrap;html=1;align=left;spacingLeft=4;",
    "whiteSpace=wrap;html=1;align=right;",
    "whiteSpace=wrap;html=1;horizontal=0;",
    "whiteSpace=wrap;html=1;verticalLabelPosition=bottom;verticalAlign=top;",
];

/// A draw.io file with a box for each of `styles`.
fn drawing(styles: &[&str]) -> String {
    let cells: String = styles
        .iter()
        .enumerate()
        .map(|(i, style)| {
            format!(
                "<mxCell id=\"c{i}\" value=\"Data entry Applications\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"100\" width=\"60\" height=\"60\" as=\"geometry\"/></mxCell>",
                100 + 150 * i
            )
        })
        .collect();
    mxfile(&[format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    )])
}

/// The ids of the shapes of the first page, in order.
fn ids(doc: &Document) -> Vec<u32> {
    doc.first_foreground_page().expect("a page").shapes.iter().map(|shape| shape.id).collect()
}

/// What the row of shape `id` says, `None` for a shape without it.
fn row(doc: &Document, id: u32) -> Option<f64> {
    let page = doc.first_foreground_page().expect("a page").id;
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).expect("the shape"));
    let found = Resolver::new(doc).resolve(&at, &CellAddr::in_row("User", None, RowKey::name("DiaCraftWrap"), "Value"))?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number())
}

fn rows(doc: &Document) -> Vec<Option<f64>> {
    ids(doc).into_iter().map(|id| row(doc, id)).collect()
}

/// What a file says of the label of each shape of `doc`: its keys and its box.
fn labels(xml: &str, doc: &Document) -> Vec<Vec<String>> {
    let said = |id: u32| {
        let id = format!("s{id}");
        let keys = KEPT.iter().map(|key| format!("{key}={}", key_of(xml, &id, key).unwrap_or_default()));
        let element = cell(xml, &id);
        let geometry = element.find("<mxGeometry").and_then(|at| element[at..].split('>').next()).expect("a box").to_owned();
        keys.chain([geometry]).collect()
    };
    ids(doc).into_iter().map(said).collect()
}

#[test]
fn a_label_saved_three_times_as_a_drawio_file_is_the_label_it_was() {
    let mut doc = reopen(&drawing(&STYLES));
    assert_eq!(rows(&doc), [Some(1.0); 5]);
    let first = labels(&save(&doc).0, &doc);
    for (label, style) in first.iter().zip(STYLES) {
        assert_eq!(label[0], "whiteSpace=wrap", "{style}: {label:?}");
        assert!(label.iter().filter(|key| key.starts_with("spacing")).all(|key| !key.contains('-')), "{style}: no margin is negative: {label:?}");
    }
    for round in 1..=3 {
        let (xml, _) = save(&doc);
        assert_eq!(labels(&xml, &doc), first, "round {round}");
        doc = reopen(&xml);
        assert_eq!(rows(&doc), [Some(1.0); 5], "round {round}");
    }
}

/// A label that draw.io cuts at its box, and one that does not wrap, are as they were.
#[test]
fn a_label_that_draw_io_cuts_or_does_not_wrap_has_no_row() {
    let doc = reopen(&drawing(&["whiteSpace=wrap;html=1;overflow=hidden;", "html=1;"]));
    assert_eq!(rows(&doc), [None, None]);
}

/// The session of `path` saved as `name` and opened from there, and the answer of the save.
fn trip(dir: &Dir, s: &mut Session, name: &str) -> (Session, Value) {
    let path = dir.path(name);
    let answer = run(s, "file.save_as", json!({ "path": path }));
    (opened(&path), answer)
}

#[test]
fn the_row_goes_along_through_every_format_and_the_label_comes_back_as_it_was() {
    let dir = Dir::new();
    let path = dir.write("words.drawio", drawing(&STYLES).as_bytes());
    let mut s = opened(&path);
    let before = s.document().unwrap().clone();
    let first = labels(&save(&before).0, &before);
    for name in ["words.diacraft", "words.vsdx", "words.odg", "again.vsdx", "last.diacraft"] {
        let answer;
        (s, answer) = trip(&dir, &mut s, name);
        assert_eq!(rows(s.document().unwrap()), [Some(1.0); 5], "{name}");
        // The row is no data of a person's: a save as an .odg says nothing of it.
        assert!(answer["notes"].as_array().is_none_or(Vec::is_empty), "{name}: {answer}");
        let doc = s.document().unwrap().clone();
        let (xml, _) = save(&doc);
        assert_eq!(labels(&xml, &doc), first, "{name}: {}", style_of(&xml, &format!("s{}", ids(&doc)[0])));
    }
}
