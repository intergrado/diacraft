//! An evidence marker's measuring line: on a drop it runs from the marker's pin to the origin of the page, and it stays there when the marker moves,
//! until a person drags the handle. The distance is the straight one to the line's end, the angle the bearing from that end to the marker (clockwise from upright, 0 to 360
//! degrees), and the two position rows read 0.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::support::native_common::Dir;
use crate::{blank_session, run};

const MARKER: &str = "crime-scene-evidence.generic-evidence";

fn session(units: &str) -> Session {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

fn drop(s: &mut Session, master: &str, page: u32, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn sheet_of(d: &Document, page: u32, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

fn held(d: &Document, at: &ShapeRef, addr: &CellAddr) -> f64 {
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at.clone()), addr)
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("no number in {addr:?}"))
}

fn direct(d: &Document, at: &ShapeRef, name: &str) -> f64 {
    held(d, at, &CellAddr::direct(name))
}

fn property(s: &Session, id: u32, name: &str) -> f64 {
    let d = s.document().unwrap();
    held(d, &sheet_of(d, 1, id), &CellAddr::in_row("Property", None, RowKey::name(name), "Value"))
}

/// What the marker's data say: the straight distance in inches and the angle in degrees; the two position rows read 0 wherever the line ends.
#[track_caller]
fn reads(s: &Session, id: u32, distance: f64, angle: f64) {
    let got = (property(s, id, "Distance"), property(s, id, "Angle").to_degrees());
    assert!((got.0 - distance).abs() < 0.0001 && (got.1 - angle).abs() < 0.0001, "the data read {got:?}, not ({distance}, {angle})");
    assert!(property(s, id, "horizontal").abs() < 1e-9 && property(s, id, "Vertical").abs() < 1e-9, "the position rows read 0");
}

/// Where the line of marker `id` of `page` ends, on the page: the handle's place carried through the marker and the groups around it, none of which is turned or flipped.
fn end_of(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let d = s.document().unwrap();
    let mut at = sheet_of(d, page, id);
    let handle = |cell: &str| held(d, &at, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell));
    let (mut x, mut y) = (handle("X"), handle("Y"));
    loop {
        x += direct(d, &at, "PinX") - direct(d, &at, "LocPinX");
        y += direct(d, &at, "PinY") - direct(d, &at, "LocPinY");
        match at.parent() {
            Some(parent) => at = parent,
            None => return (x, y),
        }
    }
}

#[track_caller]
fn ends_at(s: &Session, page: u32, id: u32, (x, y): (f64, f64)) {
    let got = end_of(s, page, id);
    assert!((got.0 - x).abs() < 0.001 && (got.1 - y).abs() < 0.001, "the line ends at {got:?}, not ({x}, {y})");
}

/// Whether the marker's measuring line is drawn.
fn line_shows(s: &Session, id: u32) -> bool {
    let d = s.document().unwrap();
    let at = SheetRef::Shape(sheet_of(d, 1, id));
    let resolver = Resolver::new(d);
    // The measuring line is the last section of the marker's own.
    let section =
        resolver.effective_sections(&at, "Geometry").expect("geometry").into_iter().max_by_key(|key| key.ix).expect("the measuring line's section");
    let shown = resolver.resolve(&at, &CellAddr::in_section("Geometry", section.ix, "NoShow")).unwrap();
    shown.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap() == 0.0
}

#[test]
fn a_dropped_markers_line_ends_at_the_origin_of_the_page() {
    for (units, scale) in [("metric", 1.0), ("us", 1.0), ("us", 100.0)] {
        let mut s = session(units);
        if scale > 1.0 {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "in", "drawing": scale, "drawing_unit": "in"}));
        }
        let id = drop(&mut s, MARKER, 1, 4.0, 5.0);
        ends_at(&s, 1, id, (0.0, 0.0));
        assert!(line_shows(&s, id), "{units} at {scale}: the line shows");
        reads(&s, id, 41f64.sqrt() * scale, 38.6598);
    }
}

#[test]
fn a_moved_markers_line_still_ends_at_the_origin() {
    let mut s = session("us");
    let id = drop(&mut s, MARKER, 1, 4.0, 5.0);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -2.0, "dy": -3.0}));
    ends_at(&s, 1, id, (0.0, 0.0));
    reads(&s, id, 8f64.sqrt(), 45.0);
}

/// The steps of the reading in their order: a move leaves the end on the origin, a drag takes it off, and it then moves along with the marker. A Reference point beside a fresh marker moves no line.
#[test]
fn a_marker_does_what_the_reading_saw() {
    let mut s = session("us");
    let id = drop(&mut s, MARKER, 1, 4.0, 5.0);
    ends_at(&s, 1, id, (0.0, 0.0));
    assert!(line_shows(&s, id));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 2.0, "dy": 0.0}));
    ends_at(&s, 1, id, (0.0, 0.0));
    run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": 6.0, "y": 6.0}));
    ends_at(&s, 1, id, (6.0, 6.0));
    reads(&s, id, 1.0, 180.0);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -1.0, "dy": 0.0}));
    ends_at(&s, 1, id, (5.0, 6.0));
    reads(&s, id, 1.0, 180.0);
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "HideReferenceLine"}));
    assert!(!line_shows(&s, id), "no line");
    let fresh = drop(&mut s, MARKER, 1, 3.0, 2.0);
    drop(&mut s, "crime-scene-evidence.reference-point", 1, 6.0, 6.0);
    ends_at(&s, 1, fresh, (0.0, 0.0));
}

/// The angle at four places round a Reference point, the marker's handle held to the point: the bearing from the point to the marker.
#[test]
fn the_angle_is_the_bearing_from_a_reference_point_to_the_marker() {
    for (dx, dy, angle, distance) in
        [(-2.0, -1.0, 243.4349, 2.2361), (2.0, -1.0, 116.5651, 2.2361), (-2.0, 3.0, 326.3099, 3.6056), (2.0, 3.0, 33.6901, 3.6056)]
    {
        let mut s = session("us");
        drop(&mut s, "crime-scene-evidence.reference-point", 1, 4.0, 4.0);
        let id = drop(&mut s, MARKER, 1, 4.0 + dx, 4.0 + dy);
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": 4.0, "y": 4.0}));
        ends_at(&s, 1, id, (4.0, 4.0));
        reads(&s, id, distance, angle);
    }
}

#[test]
fn a_dragged_handle_holds_to_a_reference_point_and_hide_reference_line_hides_the_line() {
    let mut s = session("us");
    let id = drop(&mut s, MARKER, 1, 2.0, 2.0);
    let reference = drop(&mut s, "crime-scene-evidence.reference-point", 1, 6.0, 5.0);
    run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": 6.0, "y": 5.0}));
    ends_at(&s, 1, id, (6.0, 5.0));
    reads(&s, id, 5.0, 233.1301);
    run(&mut s, "shape.move", json!({"ids": [reference], "dx": 1.0, "dy": -1.0}));
    ends_at(&s, 1, id, (7.0, 4.0));
    reads(&s, id, 29f64.sqrt(), 248.1986);
    assert!(line_shows(&s, id));
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "HideReferenceLine"}));
    assert!(!line_shows(&s, id), "Hide Reference Line hides it");
}

#[test]
fn a_handle_dragged_off_the_origin_moves_along_with_the_marker() {
    let mut s = session("us");
    let id = drop(&mut s, MARKER, 1, 2.0, 2.0);
    run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": 6.0, "y": 6.0}));
    ends_at(&s, 1, id, (6.0, 6.0));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -1.0, "dy": 0.0}));
    ends_at(&s, 1, id, (5.0, 6.0));
}

#[test]
fn a_grouped_or_copied_markers_line_still_ends_at_the_origin_of_its_page() {
    let mut s = session("us");
    let id = drop(&mut s, MARKER, 1, 4.0, 5.0);
    let square = drop(&mut s, "rectangle", 1, 6.0, 6.0);
    let group = run(&mut s, "shape.group", json!({"ids": [id, square]}))["id"].as_u64().unwrap();
    ends_at(&s, 1, id, (0.0, 0.0));
    run(&mut s, "shape.move", json!({"ids": [group], "dx": 1.0, "dy": 1.0}));
    ends_at(&s, 1, id, (0.0, 0.0));
    let page = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let first = drop(&mut s, MARKER, 1, 3.0, 3.0);
    run(&mut s, "edit.copy", json!({"ids": [first], "page": 1}));
    run(&mut s, "edit.paste", json!({"page": page}));
    let copy = s.document().unwrap().page(page).unwrap().shapes.iter().next().expect("the pasted marker").id;
    ends_at(&s, page, copy, (0.0, 0.0));
}

#[test]
fn a_saved_and_reopened_markers_line_still_ends_at_the_origin() {
    for name in ["marker.vsdx", "marker.odg", "marker.diacraft"] {
        let dir = Dir::new();
        let mut s = session("us");
        let id = drop(&mut s, MARKER, 1, 4.0, 5.0);
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        ends_at(&again, 1, id, (0.0, 0.0));
        run(&mut again, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 1.0}));
        ends_at(&again, 1, id, (0.0, 0.0));
        assert!(line_shows(&again, id), "{name}");
    }
}
