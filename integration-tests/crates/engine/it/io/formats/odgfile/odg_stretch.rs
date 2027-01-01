//! In the engine: a custom shape that stretches at a point keeps its round corners through a resize, a save writes the frame
//! alone, a drag of its handle writes the modifier in the view box's own units, and an edited outline is written without the stretch.

use diacraft_doc::{CellAddr, Document, RowKey, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_drawing, read_back};

/// The geometry element of a rounded rectangle, as a program writes one: its stretch points stated.
const GEOMETRY: &str = r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="round-rectangle" draw:path-stretchpoint-x="10800" draw:path-stretchpoint-y="10800" draw:text-areas="3600 3600 18000 18000" draw:enhanced-path="M 3600 0 L ?r 0 Q 21600 0 21600 3600 L 21600 ?b Q 21600 21600 ?r 21600 L 3600 21600 Q 0 21600 0 ?b L 0 3600 Q 0 0 3600 0 Z N"><draw:equation draw:name="r" draw:formula="right-3600"/><draw:equation draw:name="b" draw:formula="bottom-3600"/></draw:enhanced-geometry>"#;

/// A shape whose handle at `$0` across moves the point the upper line starts at.
const HANDLED: &str = r#"<draw:enhanced-geometry svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500" draw:modifiers="250" draw:enhanced-path="M $0 0 L 1000 0 1000 1000 0 1000 0 500 Z N"><draw:handle draw:handle-position="$0 0"/></draw:enhanced-geometry>"#;

/// A shape `R` of `w` by `h` cm at (2, 3) cm with the geometry element `geometry`.
fn drawing(w: f64, h: f64, geometry: &str) -> Drawing {
    Drawing::new().page(&format!(
        r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="R" svg:x="2cm" svg:y="3cm" svg:width="{w}cm" svg:height="{h}cm">{geometry}</draw:custom-shape>"#
    ))
}

fn shape(doc: &Document) -> &Shape {
    let id = id_of(doc, 0, "R");
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap()
}

fn cell(s: &Shape, addr: &CellAddr) -> f64 {
    match s.sheet.lookup(addr) {
        diacraft_doc::Lookup::Found(c) => c.value.as_ref().and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN),
        _ => panic!("no cell {addr:?}"),
    }
}

fn row(s: &Shape, ix: u32, name: &str) -> f64 {
    cell(s, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), name))
}

fn user(s: &Shape, name: &str) -> f64 {
    cell(s, &CellAddr::in_row("User", None, RowKey::name(name), "Value"))
}

/// The frame's size in cm.
fn size(s: &Shape) -> (f64, f64) {
    let n = |name: &str| s.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) * 2.54;
    (n("Width"), n("Height"))
}

/// The corners of the rounded rectangle are a sixth of the shorter side wide and high: the upper side starts and ends there, and the right side too.
#[track_caller]
fn assert_round(s: &Shape) {
    let (w, h) = size(s);
    let r = w.min(h) / 6.0;
    let near = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 1e-3, "{w} by {h}: {what} is {a}, not {b}");
    near(row(s, 1, "X") * 2.54, r, "the upper line's start");
    near(row(s, 2, "X") * 2.54, w - r, "the upper line's end");
    near(row(s, 3, "X") * w, w, "the right edge");
    near(row(s, 3, "Y") * h, h - r, "the corner's end, from the bottom");
    near(row(s, 4, "Y") * 2.54, r, "the right side's end, from the bottom");
}

/// Resizes shape `R` to `w` by `h` cm about its lower left corner.
fn resize(s: &mut Session, w: f64, h: f64) {
    let id = id_of(s.document().unwrap(), 0, "R");
    let (x, y) = {
        let shape = shape(s.document().unwrap());
        let n = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
        (n("PinX") - n("LocPinX"), n("PinY") - n("LocPinY"))
    };
    run(s, "shape.resize", json!({ "id": id, "x": x, "y": y, "width": w / 2.54, "height": h / 2.54 }));
}

#[test]
fn a_rounded_rectangle_keeps_its_corners_round_through_a_resize() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(4.0, 16.0, GEOMETRY));
    assert_round(shape(s.document().unwrap()));
    resize(&mut s, 16.0, 4.0);
    assert_round(shape(s.document().unwrap()));
    resize(&mut s, 8.0, 8.0);
    assert_round(shape(s.document().unwrap()));
}

#[test]
fn a_save_of_a_resized_one_writes_the_frame_and_leaves_the_geometry_alone() {
    let dir = Dir::new();
    let made = drawing(4.0, 16.0, GEOMETRY);
    let mut s = open_drawing(&dir, &made);
    save(&mut s);
    assert_eq!(dir.read("a.odg"), made.bytes(), "a save with no change leaves the bytes");
    resize(&mut s, 16.0, 4.0);
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(GEOMETRY), "the geometry element is as it was: {content}");
    let (read, _) = read_back(&dir.read("a.odg"));
    let (was, now) = (shape(s.document().unwrap()), shape(&read));
    assert_round(now);
    let formulas = |s: &Shape| -> Vec<Option<String>> {
        ["X", "Y"].iter().flat_map(|n| (1..=8).map(move |ix| (ix, n))).map(|(ix, n)| formula(s, ix, n)).collect()
    };
    assert_eq!(formulas(was), formulas(now));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

fn formula(s: &Shape, ix: u32, name: &str) -> Option<String> {
    match s.sheet.lookup(&CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), name)) {
        diacraft_doc::Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

#[test]
fn a_dragged_handle_writes_the_modifier_in_the_view_box_and_keeps_it_through_a_resize() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(12.0, 4.0, HANDLED));
    let id = id_of(s.document().unwrap(), 0, "R");
    assert!((user(shape(s.document().unwrap()), "ODFMod0") - 250.0).abs() < 1e-6, "1 cm of a frame of 12 by 4");
    run(&mut s, "shape.move_control", json!({ "id": id, "row": "Row_1", "dx": 1.0 / 2.54, "dy": 0.0 }));
    let dragged = |s: &Session| {
        let shape = shape(s.document().unwrap());
        (user(shape, "ODFMod0"), row(shape, 1, "X") * 2.54)
    };
    let near = |(a, b): (f64, f64), (c, d): (f64, f64)| assert!((a - c).abs() < 1e-3 && (b - d).abs() < 1e-3, "({a}, {b}) is not ({c}, {d})");
    near(dragged(&s), (500.0, 2.0));
    resize(&mut s, 4.0, 12.0);
    // The box is now as wide as the frame: 500 of 1000 stands at 2 cm of 4, and the number stays.
    near(dragged(&s), (500.0, 2.0));
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"draw:modifiers="500""#), "{content}");
}

#[test]
fn an_outline_that_a_person_changes_is_written_without_the_stretch() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(16.0, 4.0, GEOMETRY));
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.X2", "formula": "Width*0.5" }));
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(!content.contains("path-stretchpoint"), "{content}");
    assert!(!content.contains(r#"draw:type="round-rectangle""#), "{content}");
    // Without the stretch the text area is a rectangle of the view box, so that every program puts the words where DiaCraft does: 0.667 to 3.333 cm both ways.
    let area = content.split(r#"draw:text-areas=""#).nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default();
    let sides: Vec<f64> = area.split_ascii_whitespace().filter_map(|n| n.parse().ok()).collect();
    assert!(sides.len() == 4 && sides.iter().zip([900.0, 3600.0, 4500.0, 18000.0]).all(|(now, want)| (now - want).abs() < 0.01), "{area}");
    let (read, _) = read_back(&dir.read("a.odg"));
    let now = shape(&read);
    assert!((row(now, 2, "X") - row(shape(s.document().unwrap()), 2, "X")).abs() < 1e-4);
    // The words stay where they were: the text area is written for the frame as it is.
    let (was, now_box) = (shape(s.document().unwrap()), now);
    for name in ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight"] {
        let n = |s: &Shape| s.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN);
        assert!((n(was) - n(now_box)).abs() < 1e-3, "{name}: {} against {}", n(was), n(now_box));
    }
}

#[test]
fn the_glue_points_of_a_changed_outline_stay_where_they_are() {
    let dir = Dir::new();
    let geometry = GEOMETRY.replace("draw:enhanced-path=", r#"draw:glue-points="21600 10800 10800 21600" draw:enhanced-path="#);
    let mut s = open_drawing(&dir, &drawing(16.0, 4.0, &geometry));
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.X2", "formula": "Width*0.5" }));
    save(&mut s);
    let (read, _) = read_back(&dir.read("a.odg"));
    // The middle of the right side, and a point of the lower side 2 cm along, where the stretch had put them.
    let glue = |(ix, name): (u32, &str)| cell(shape(&read), &CellAddr::in_row("Connection", None, RowKey::Ix(ix), name)) * 2.54;
    let points = [(4, "X"), (4, "Y"), (5, "X"), (5, "Y")].map(glue);
    assert!(points.iter().zip([16.0, 2.0, 2.0, 0.0]).all(|(now, want)| (now - want).abs() < 1e-3), "{points:?}");
}
