//! The unit of a length comes back from an `.odg`: a field that shows a cell in inches
//! shows it in inches after the file is opened again, whatever is recalculated, both after a save that writes the whole drawing from the model and
//! after one that writes into an opened file.

use diacraft_doc::TextPart;
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, part_of, rect};

/// What the two fields of [`add_measured`] show: the width of the one shape and the pin of the other, twice.
const AS_MADE: [&str; 2] = ["4", "W 2.00 in."];

fn first_page(s: &Session) -> u64 {
    u64::from(s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id)
}

/// Drops a rectangle and gives it a box 2 in by 1 in whose left edge is 1 in across, so that its `PinX` is 2 in. The place and the size are given in inches, whatever unit the page has.
fn two_inches(s: &mut Session, page: u64, y: f64) -> u64 {
    let id = run(s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2.0, "y": y }))["id"].as_u64().unwrap();
    run(s, "shape.resize", json!({ "id": id, "x": 1.0, "y": y, "width": 2.0, "height": 1.0 }));
    run(s, "shape.size", json!({ "ids": [id], "width": 2.0, "unit": "IN" }));
    run(s, "shape.place", json!({ "ids": [id], "x": 2.0, "unit": "IN" }));
    id
}

/// A shape with a field of its width, and one with a custom field of its `PinX` twice.
fn add_measured(s: &mut Session) {
    let page = first_page(s);
    let one = two_inches(s, page, 1.0);
    run(s, "shape.set_text", json!({ "id": one, "text": "W " }));
    run(s, "text.insert_field", json!({ "id": one, "category": "geometry", "field": "width" }));
    let two = two_inches(s, page, 4.0);
    run(s, "text.insert_field", json!({ "id": two, "category": "custom", "formula": "PinX*2" }));
}

/// The text of every shape that holds a field, the characters and what the fields show, in order.
fn field_texts(s: &Session) -> Vec<String> {
    let mut shown: Vec<String> = s
        .document()
        .unwrap()
        .pages
        .iter()
        .flat_map(|p| p.shapes.iter())
        .filter_map(|shape| {
            let parts = &shape.text.as_ref()?.parts;
            parts.iter().any(|p| matches!(p, TextPart::Fld { .. })).then(|| {
                parts
                    .iter()
                    .map(|part| match part {
                        TextPart::Chars(c) => c.to_string(),
                        TextPart::Fld { text, .. } => text.to_string(),
                        _ => String::new(),
                    })
                    .collect()
            })
        })
        .collect();
    shown.sort();
    shown
}

/// The file at `path` opened again and recalculated by a new page.
fn reopened_and_recalculated(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    run(&mut s, "page.add", json!({}));
    s
}

fn drawing_scale_unit(s: &Session) -> Option<String> {
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap();
    page.sheet.cell("DrawingScale").and_then(|c| c.unit.as_deref().map(str::to_owned))
}

#[test]
fn a_field_in_inches_on_a_page_that_measures_in_millimetres_shows_inches_after_a_save_as_odg() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    add_measured(&mut s);
    run(&mut s, "page.units", json!({ "units": "MM" }));
    assert_eq!(field_texts(&s), AS_MADE);
    assert_eq!(drawing_scale_unit(&s).as_deref(), Some("MM"));
    let path = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let back = reopened_and_recalculated(&path);
    assert_eq!(field_texts(&back), AS_MADE);
    assert_eq!(drawing_scale_unit(&back).as_deref(), Some("MM"), "the page's measurement units");
}

/// The opened drawing is in centimetres, so the save writes the new shapes in centimetres and names their unit beside them.
#[test]
fn a_field_in_inches_shows_inches_after_a_save_into_an_opened_drawing_in_centimetres() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &Drawing::new().page("").bytes());
    add_measured(&mut s);
    assert_eq!(field_texts(&s), AS_MADE);
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:width="5.08cm""#), "another program reads the width in the page's unit: {content}");
    let back = reopened_and_recalculated(&dir.path("a.odg"));
    assert_eq!(field_texts(&back), AS_MADE);
}

/// An edit of nothing but the unit a length shows in is saved, and the markup says the length as it did.
#[test]
fn a_width_typed_in_inches_over_the_same_width_in_centimetres_is_kept_by_a_save() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&rect("Box", (1.0, 1.0, 5.08, 2.54), ""));
    let mut s = open_bytes_in(&dir, "a.odg", &drawing.bytes());
    let id = id_of(s.document().unwrap(), 0, "Box");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "2 in" }));
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:width="5.08cm""#), "{content}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("a.odg") }));
    let page = back.document().unwrap().pages.iter().find(|p| !p.background).unwrap();
    let width = page.shapes.iter().find(|s| s.name_u.as_deref() == Some("Box")).and_then(|s| s.sheet.cell("Width")).unwrap();
    assert!(width.unit.as_deref().is_some_and(|unit| unit.eq_ignore_ascii_case("IN")), "{width:?}");
}

/// The first member of a group holds its element in millimetres on a page of inches. Whatever unit its width is typed in, the group's lengths are told against what the file has: the save after
/// it is no edit, and leaves the file as it is.
#[test]
fn a_width_typed_in_another_unit_in_a_group_is_saved_once() {
    let mut misses = Vec::new();
    for typed in ["3 cm", "1.4 in", "31 mm"] {
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        for x in [1.0, 5.0] {
            run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 2.0]] }));
        }
        run(&mut s, "shape.group", json!({ "page": 1, "ids": [1, 2] }));
        run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
        let made = dir.read("new.odg");
        let content = content_of(&made);
        let inches = r#"svg:width="1in" svg:height="1in" svg:x="1in" svg:y="9in""#;
        let millimetres = r#"svg:width="25.4mm" svg:height="25.4mm" svg:x="25.4mm" svg:y="228.6mm""#;
        assert!(content.contains(inches), "{content}");
        let mut s = open_bytes_in(&dir, "a.odg", &with_content(&made, &content.replacen(inches, millimetres, 1)));
        run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "Width", "formula": typed }));
        run(&mut s, "file.save", json!({}));
        let first = dir.read("a.odg");
        let said = run(&mut s, "file.save", json!({}));
        if said["edited"] != false || dir.read("a.odg") != first {
            let entries = |bytes: &[u8]| part_of(bytes, "DiaCraft/document.xml");
            misses.push(format!("{typed}: {said}\n{}\n{}", entries(&first), entries(&dir.read("a.odg"))));
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}
