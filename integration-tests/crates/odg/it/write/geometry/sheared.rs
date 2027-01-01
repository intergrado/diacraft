//! A sheared polyline or path, saved again. The file keeps its `draw:transform` and its points while the form is as it was (a move changes the translation alone); a resize or a turn writes the outline as
//! it is seen, with no shear left to apply twice.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::read::shapes::sheared::{assert_points, page_points};
use crate::support::drawing::{Drawing, cm, shape};
use crate::write::plan::write_core::{Open, open, open_bytes, part, set_num, shape_mut};

const TURN: &str = "skewX (0.4) rotate (0.5) translate (7cm 1cm)";

fn drawing() -> Open {
    let body = format!(
        r#"<draw:polyline draw:name="p" draw:transform="{TURN}" svg:width="3cm" svg:height="2cm" svg:viewBox="0 0 3000 2000" draw:points="0,0 3000,1000 1000,2000 2000,0"/><draw:path draw:name="q" draw:transform="skewX (0.4) translate (2cm 8cm)" svg:width="3cm" svg:height="2cm" svg:viewBox="0 0 3000 2000" svg:d="M0 0L3000 1000L1000 2000L2000 0"/>"#
    );
    open(&Drawing::a4().page(&body))
}

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).expect("a save")
}

/// The shape of the first page at `at`, to change.
fn set(o: &mut Open, at: usize, cells: &[(&str, f64)]) {
    let id = shape(&o.doc, 0, at).id;
    for (name, value) in cells {
        set_num(shape_mut(&mut o.doc, 0, id), name, *value);
    }
}

#[test]
fn a_save_without_a_change_keeps_sheared_outlines_byte_for_byte() {
    let o = drawing();
    assert_eq!(save(&o).bytes, o.bytes);
}

#[test]
fn a_moved_sheared_outline_keeps_its_shear_and_only_its_translation_changes() {
    let mut o = drawing();
    let pin = crate::support::drawing::num(crate::support::drawing::cell(shape(&o.doc, 0, 0), "PinX"));
    set(&mut o, 0, &[("PinX", pin + cm(1.0))]);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r#"draw:transform="skewX (0.4) rotate (0.5) translate (8cm 1cm)""#), "{content}");
    assert!(content.contains(r#"draw:points="0,0 3000,1000 1000,2000 2000,0""#), "{content}");
    let back = open_bytes(saved.bytes);
    assert_points(&page_points(shape(&back.doc, 0, 0)), &page_points(shape(&o.doc, 0, 0)), 1e-6);
}

#[test]
fn a_resized_sheared_outline_is_written_as_it_is_seen() {
    for at in [0, 1] {
        let mut o = drawing();
        let width = crate::support::drawing::num(crate::support::drawing::cell(shape(&o.doc, 0, at), "Width"));
        set(&mut o, at, &[("Width", 2.0 * width), ("LocPinX", width)]);
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        assert!(content.contains("<draw:custom-shape"), "{content}");
        let changed = if at == 0 { r#"draw:points"# } else { r#"svg:d="M0 0L3000 1000"# };
        assert!(!content.contains(changed) && content.matches("skewX").count() == 1, "{content}");
        assert!(saved.notes.is_empty(), "{:?}", saved.notes);
        let back = open_bytes(saved.bytes);
        assert_points(&page_points(shape(&back.doc, 0, at)), &page_points(shape(&o.doc, 0, at)), 0.01);
    }
}

fn polygon_drawing() -> Open {
    let body = format!(
        r#"<draw:polygon draw:name="p" draw:transform="{TURN}" svg:width="3cm" svg:height="2cm" svg:viewBox="0 0 3000 2000" draw:points="0,0 3000,1000 1000,2000 2000,0"/>"#
    );
    open(&Drawing::a4().page(&body))
}

/// Flips the shape `at` about its own centre as the flip command does: the flip toggles, and the turn is negated.
fn flip(o: &mut Open, at: usize, cell: &str) {
    let id = shape(&o.doc, 0, at).id;
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    let was = sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(0.0);
    let now = if (was - 1.0).abs() <= 0.5 { 0.0 } else { 1.0 };
    sheet.cells.insert(CellName::new(cell), Cell::constant(Value::from_number(now).unwrap()));
    if let Some(angle) = sheet.cells.get_mut("Angle")
        && let Some(value) = angle.value.as_ref().and_then(Value::number)
    {
        angle.value = Value::from_number(-value);
    }
}

fn assert_flipped_polygon_is_written_as_it_is_seen(flips: &[&str]) {
    let mut o = polygon_drawing();
    for cell in flips {
        flip(&mut o, 0, cell);
    }
    let saved = write_with(&o.doc, None, &WriteOptions::default()).expect("a save");
    let content = part(&saved.bytes, "content.xml");
    let back = open_bytes(saved.bytes);
    // The corners are in centimetres; one millionth of an inch is 2.54 millionths of a centimetre.
    assert_points(&page_points(shape(&back.doc, 0, 0)), &page_points(shape(&o.doc, 0, 0)), 2.54e-6);
    assert!(!content.contains("skewX"), "{content}");
}

#[test]
fn a_sheared_polygon_flipped_across_is_written_as_it_is_seen() {
    assert_flipped_polygon_is_written_as_it_is_seen(&["FlipX"]);
}

#[test]
fn a_sheared_polygon_flipped_down_is_written_as_it_is_seen() {
    assert_flipped_polygon_is_written_as_it_is_seen(&["FlipY"]);
}

#[test]
fn a_sheared_polygon_flipped_both_ways_is_written_as_it_is_seen() {
    assert_flipped_polygon_is_written_as_it_is_seen(&["FlipX", "FlipY"]);
}

/// Sets the cell `X` of the row `ix` of the outline of the shape `at`, as a person who moves a vertex does.
fn move_vertex(o: &mut Open, at: usize, ix: u32, x: f64) {
    let id = shape(&o.doc, 0, at).id;
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry").expect("an outline");
    let row = Arc::make_mut(section).rows.iter_mut().find(|row| row.ix == Some(ix)).expect("a row");
    Arc::make_mut(row).cells.get_mut("X").expect("a cell X").value = Value::from_number(x);
}

#[test]
fn a_moved_vertex_of_a_sheared_outline_is_written_before_the_shear() {
    // The third point, at the bottom, stands in the middle of the 3 cm before the shear; the box of the sheared frame is wider by the lean of its 2 cm.
    let seen = 1.5 / (3.0 + 2.0 * 0.4f64.tan());
    let written = [r#"draw:points="0,0 3000,1000 1500,2000 2000,0""#, r#"svg:d="M 0 0 L 3000 1000 L 1500 2000 L 2000 0""#];
    for (at, written) in written.into_iter().enumerate() {
        let mut o = drawing();
        move_vertex(&mut o, at, 3, seen);
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        // The frame did not change, so both elements keep their transforms.
        assert!(content.contains(written) && content.matches("skewX").count() == 2, "{content}");
        let back = open_bytes(saved.bytes);
        assert_points(&page_points(shape(&back.doc, 0, at)), &page_points(shape(&o.doc, 0, at)), 0.01);
    }
}

#[test]
fn a_new_file_from_the_drawing_writes_sheared_outlines_as_they_are_seen() {
    let o = drawing();
    let saved = write_with(&o.doc, None, &WriteOptions::default()).expect("a save");
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains("skewX (0.4) rotate (0.5)"), "an unchanged outline keeps its transform: {content}");
    let back = open_bytes(saved.bytes);
    for at in [0, 1] {
        assert_points(&page_points(shape(&back.doc, 0, at)), &page_points(shape(&o.doc, 0, at)), 0.01);
    }

    // And a resized one is written from its rows.
    let mut o = drawing();
    let width = crate::support::drawing::num(crate::support::drawing::cell(shape(&o.doc, 0, 0), "Width"));
    set(&mut o, 0, &[("Width", 2.0 * width), ("LocPinX", width)]);
    let saved = write_with(&o.doc, None, &WriteOptions::default()).expect("a save");
    let back = open_bytes(saved.bytes);
    assert_points(&page_points(shape(&back.doc, 0, 0)), &page_points(shape(&o.doc, 0, 0)), 0.01);
}
