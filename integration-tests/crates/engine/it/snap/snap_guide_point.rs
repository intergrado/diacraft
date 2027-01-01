//! A shape pulled to a guide by a connection point of its own (vector V21): it snaps, and only a side or the middle holds it. The
//! settings are the vector's: Guides on and nothing else that pulls (no grid, ruler or dynamic grid), 100 percent zoom (96 screen points to an inch), paper inches, y up. The shape is
//! a rectangle 2 by 1 inch with a connection point of its own at (0.5, 1) of its frame, and the guide is upright at x 4.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, Row, Section, Shape, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::snap::guides::add_guide;
use diacraft_engine::snap::{
    Anchor, Axis, MAX_GUIDES, MAX_LIBRARY_QUERIES, MAX_OWN_POINTS, Query, Rect, SnapPage, SnapSettings, Snapped, Subject, Target, Use, snap,
};
use diacraft_testkit::build::{DocBuilder, PageBuilder};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapeops::shapeops::{Build, put};
use crate::snap::snap_container::{page_of, rect};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// A shape `size` with its pin at `pin` and one connection row for each of `points` (in the shape's frame, numbered from 0).
fn with_points(id: u32, size: (f64, f64), pin: (f64, f64), points: &[(f64, f64)]) -> Shape {
    let mut shape = Build::new(id, size.0, size.1).pin(pin.0, pin.1).build();
    let mut section = Section::new("Connection", None);
    for (ix, (x, y)) in points.iter().enumerate() {
        let mut row = Row { ix: Some(u32::try_from(ix).unwrap()), ..Row::default() };
        let inches = |n: f64| Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN");
        row.cells.insert(CellName::new("X"), inches(*x));
        row.cells.insert(CellName::new("Y"), inches(*y));
        row.cells.insert(CellName::new("DirX"), Cell::constant(Value::from_text("0")));
        row.cells.insert(CellName::new("DirY"), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape
}

/// A session where only guides pull.
fn guides_only() -> Session {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    s
}

fn guide(s: &mut Session, orientation: &str, at: f64) -> u32 {
    u32::try_from(run(s, "guide.add", json!({"page": 1, "orientation": orientation, "at": at}))["id"].as_u64().unwrap()).unwrap()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The value of a cell, found by inheritance.
fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// What a shape holds itself in a cell: the formula's text.
fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|sh| sh.sheet.cell(name).and_then(|c| c.formula.text().map(str::to_owned)))
}

fn rows_from(s: &Session, id: u32) -> usize {
    s.document().unwrap().page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).count()
}

/// Where the shape's connection point numbered `n` (from 1) is along x, from its pose and its row's `X`.
fn point_x(s: &Session, id: u32, x_in_frame: f64) -> f64 {
    value(s, id, "PinX") - value(s, id, "LocPinX") + x_in_frame
}

#[test]
fn a_connection_point_lands_on_an_upright_guide_and_does_not_hold_the_shape() {
    // Dragged so the point is at x 3.97 the rectangle lands with it at 4: `PinX` is the number 4.5, there is no row, and the guide moved to 5 leaves the rectangle.
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)])]);
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.53, "dy": 0.0, "snap": true}));
    assert_eq!((&moved["snap"]["hits"][0]["target"], &moved["snap"]["hits"][0]["anchor"]), (&json!("guide"), &json!("point")), "{moved}");
    assert_eq!((&moved["snap"]["holds"], &moved["snap"]["held"]), (&json!([]), &json!([])), "{moved}");
    assert!(near(value(&s, 100, "PinX"), 4.5) && near(value(&s, 100, "PinY"), 3.0), "{} {}", value(&s, 100, "PinX"), value(&s, 100, "PinY"));
    assert_eq!((formula(&s, 100, "PinX"), formula(&s, 100, "AlignLeft"), rows_from(&s, 100)), (None, None, 0), "a number and no hold");
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near(value(&s, 100, "PinX"), 4.5) && near(value(&s, 100, "PinY"), 3.0), "the rectangle stays: {}", value(&s, 100, "PinX"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_side_or_the_middle_on_the_guide_holds_a_shape_that_has_a_point() {
    // The same rectangle let go with its left side at 3.97, and with its middle at 4.03, where its point is 0.47 from the guide: held by the part that is on it, and it follows.
    for (dx, cell, pin) in [(-1.03, "AlignLeft", 5.0), (-1.97, "AlignCenter", 4.0)] {
        let mut s = guides_only();
        let g = guide(&mut s, "vertical", 4.0);
        put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)])]);
        let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": dx, "dy": 0.0, "snap": true}));
        assert_eq!((&moved["snap"]["holds"][0]["cell"], &moved["snap"]["held"]), (&json!(cell), &json!([100])), "{moved}");
        assert!(near(value(&s, 100, "PinX"), pin) && rows_from(&s, 100) == 1, "{cell}: {}", value(&s, 100, "PinX"));
        run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
        assert!(near(value(&s, 100, "PinX"), pin + 1.0), "{cell}: it follows the guide: {}", value(&s, 100, "PinX"));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_shape_with_points_at_its_middles_is_held_to_two_guides_that_are_farther_off_together_than_the_guides_reach() {
    // The points of a stock rectangle are the middles of its sides, as near to a guide as a side is. The left side is 0.08 inch (7.7 pixels) from the upright guide and the bottom 0.08
    // from the level one: 0.113 together, past the guides' 10 pixels, and each pulls its own axis all the same. Both sides hold it.
    let mut s = guides_only();
    let (upright, level) = (guide(&mut s, "vertical", 4.0), guide(&mut s, "horizontal", 5.0));
    put(&mut s, vec![with_points(100, (2.0, 1.0), (8.0, 8.0), &[(1.0, 0.0), (2.0, 0.5), (1.0, 1.0), (0.0, 0.5)])]);
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": 5.08 - 8.0, "dy": 5.58 - 8.0, "snap": true}));
    assert!(near(value(&s, 100, "PinX"), 5.0) && near(value(&s, 100, "PinY"), 5.5), "{moved}");
    assert_eq!(rows_from(&s, 100), 2, "held to {upright} and {level}: {moved}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_edge_at_the_distance_of_a_point_holds_the_shape_by_the_edge() {
    // Dragged so its left edge is at 3.97 it is held by the edge as before. A point on the left edge is as near as the edge, and the edge wins at one distance.
    let mut s = guides_only();
    guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.0, 1.0)])]);
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.03, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["holds"][0]["anchor"], json!("low"), "{moved}");
    assert!(formula(&s, 100, "AlignLeft").is_some_and(|f| !f.contains("Connections")), "{:?}", formula(&s, 100, "AlignLeft"));
    assert!(near(value(&s, 100, "PinX"), 5.0), "the left edge is on the guide: {}", value(&s, 100, "PinX"));
}

#[test]
fn of_several_points_the_nearest_to_a_guide_lands_on_it() {
    // Two points, 1 inch apart: the second is 0.01 from the guide and the first 0.99, so the second is the one that lands on it.
    let mut s = guides_only();
    guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0), (1.5, 1.0)])]);
    // The left edge is at 5; the second point at 6.5; a move of -2.51 puts it at 3.99.
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -2.51, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["hits"][0]["anchor"], json!("point"), "{moved}");
    assert!(near(point_x(&s, 100, 1.5), 4.0), "{}", point_x(&s, 100, 1.5));
    assert_eq!(rows_from(&s, 100), 0);
}

#[test]
fn a_point_out_of_reach_is_not_pulled() {
    let mut s = guides_only();
    guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)])]);
    // The point would be 0.3 inch from the guide: out of the 10 pixels (0.104 inch) the guides pull.
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.2, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["hits"], json!([]), "{moved}");
    assert!(near(value(&s, 100, "PinX"), 4.8), "{}", value(&s, 100, "PinX"));
}

#[test]
fn a_guide_whose_place_is_a_formula_carries_the_shape_held_to_it_and_its_connector() {
    // A guide made to follow another shape (its `PinX` reads shape 102's): the shape held to it by its left side follows when 102 moves, and the connector glued to the shape's
    // point, half an inch in from that side, is routed again.
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(
        &mut s,
        vec![
            with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)]),
            Build::new(101, 1.0, 1.0).pin(10.0, 8.0).build(),
            Build::new(102, 1.0, 1.0).pin(10.0, 6.0).build(),
        ],
    );
    run(&mut s, "sheet.set_cell", json!({"id": g, "cell": "PinX", "formula": "Sheet.102!PinX-6"}));
    assert!(near(value(&s, g, "PinX"), 4.0), "{}", value(&s, g, "PinX"));
    run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.03, "dy": 0.0, "snap": true}));
    assert_eq!(rows_from(&s, 100), 1);
    let c = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": 100, "point": 0}, "to": {"id": 101}}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.move", json!({"ids": [102], "dx": 1.0, "dy": 0.0}));
    assert!(near(value(&s, g, "PinX"), 5.0), "the guide follows 102: {}", value(&s, g, "PinX"));
    assert!(near(point_x(&s, 100, 0.5), 5.5), "the shape follows the guide: {}", point_x(&s, 100, 0.5));
    assert!(near(value(&s, c, "BeginX"), 5.5), "the connector is routed again: {}", value(&s, c, "BeginX"));
    assert_eq!(check_session(&s), Ok(()));
}

// ---- a file that holds a shape to a guide by a point ----------------------------------------------------------------------------------------------------

/// A drawing opened from a `.vsdx` that holds shape 1, the rectangle of the vector, to the upright guide 7 at x 4 by its connection point: the glued cell is the guide's call less the
/// point's place, so the left side is at 3.5 and the pin at (4.5, 3).
fn held_by_a_point_in_a_file() -> Session {
    let marker = |n: &str| format!(r#"<Cell N="{n}" V="1" F="_MARKER(1)"/>"#);
    let call = |f: &str| format!("{f}(Sheet.7!PinX,Sheet.7!PinY,Sheet.7!Angle,4.5 DL,3 DL,Sheet.7!Angle+90 deg)");
    let one = shape(
        1,
        &format!(
            r#"<Cell N="PinX" V="4.5" F="LocPinX+AlignLeft"/><Cell N="PinY" V="3" F="LocPinY+AlignMiddle-Height/2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="AlignLeft" V="3.5" F="{}-Connections.X1"/><Cell N="AlignMiddle" V="3" F="{}"/>{}{}{}{}<Section N="Connection"><Row IX="0"><Cell N="X" V="0.5"/><Cell N="Y" V="1"/></Row></Section>"#,
            call("INTERSECTX"),
            call("INTERSECTY"),
            marker("AlignCenter"),
            marker("AlignRight"),
            marker("AlignTop"),
            marker("AlignBottom")
        ),
    );
    let guide_cells = r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="0"/><Cell N="Width" V="0"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="1.5707963267949"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="InfiniteLine" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="1"/><Cell N="B" V="0"/></Row></Section>"#;
    let seven = shape_with(7, r#" Type="Guide""#, guide_cells);
    let connects = r#"<Connect FromSheet="1" FromCell="AlignLeft" FromPart="1" ToSheet="7" ToCell="Angle" ToPart="4"/>"#;
    let bytes = {
        let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
        VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&format!("{seven}{one}")).connects(connects)).build()
    };
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("diacraft-snap-guide-point-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("held-by-a-point.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path.to_str().unwrap()}));
    std::fs::remove_dir_all(&dir).unwrap();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    assert!(near(value(&s, 1, "PinX"), 4.5) && rows_from(&s, 1) == 1, "as the file has it: {}", value(&s, 1, "PinX"));
    s
}

/// Shape 1 of [`held_by_a_point_in_a_file`] is held no more and stands with its pin at `pin`, and stays there when the guide moves.
fn assert_let_go(s: &mut Session, pin: (f64, f64), what: &str) {
    let at = |s: &Session| (value(s, 1, "PinX"), value(s, 1, "PinY"));
    assert!(near(at(s).0, pin.0) && near(at(s).1, pin.1), "{what}: it stands at {:?} and not at {pin:?}", at(s));
    assert_eq!((rows_from(s, 1), formula(s, 1, "AlignLeft")), (0, None), "{what}");
    run(s, "guide.move", json!({"id": 7, "at": 7.0}));
    assert!(near(at(s).0, pin.0) && near(at(s).1, pin.1), "{what}: the guide carries it no more: {:?}", at(s));
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn a_file_s_shape_held_by_a_point_follows_its_guide_and_so_does_the_connector_glued_to_the_point() {
    let mut s = held_by_a_point_in_a_file();
    put(&mut s, vec![Build::new(101, 1.0, 1.0).pin(10.0, 8.0).build()]);
    let c = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": 1, "point": 0}, "to": {"id": 101}}))["id"].as_u64().unwrap()).unwrap();
    assert!(near(value(&s, c, "BeginX"), 4.0), "{}", value(&s, c, "BeginX"));
    run(&mut s, "guide.move", json!({"id": 7, "at": 5.0}));
    assert!(near(value(&s, 1, "PinX"), 5.5) && near(value(&s, 1, "PinY"), 3.0), "{} {}", value(&s, 1, "PinX"), value(&s, 1, "PinY"));
    assert!(near(value(&s, c, "BeginX"), 5.0), "the connector's end is on the point: {}", value(&s, c, "BeginX"));
    assert!(formula(&s, 1, "AlignLeft").is_some_and(|f| f.ends_with("-Connections.X1")), "the cell is as the file has it");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_file_s_shape_held_by_a_point_is_released_where_it_stands_by_any_move() {
    let moves = [
        ("off the guide", "shape.move", json!({"ids": [1], "dx": 0.5, "dy": 0.0}), (5.0, 3.0)),
        ("along the guide", "shape.move", json!({"ids": [1], "dx": 0.0, "dy": 1.0}), (4.5, 4.0)),
        ("up alone, which writes the free axis and not the glued one", "shape.place", json!({"ids": [1], "y": 4.0}), (4.5, 4.0)),
        ("back to the guide by its point", "shape.move", json!({"ids": [1], "dx": 0.04, "dy": 1.0, "snap": true}), (4.5, 4.0)),
        ("a resize from the right handle", "shape.resize", json!({"id": 1, "x": 3.5, "y": 2.5, "width": 4.0, "height": 1.0}), (5.5, 3.0)),
    ];
    for (what, command, params, pin) in moves {
        let mut s = held_by_a_point_in_a_file();
        run(&mut s, command, params);
        assert_let_go(&mut s, pin, what);
    }
}

/// Shape 1 of [`held_by_a_point_in_a_file`] stands with its pin at `pin` and its connection point on the guide, held by the cells of the file, and the guide carries it on when it moves.
fn assert_still_held(s: &mut Session, pin: (f64, f64), what: &str) {
    let at = |s: &Session| (value(s, 1, "PinX"), value(s, 1, "PinY"));
    assert!(near(at(s).0, pin.0) && near(at(s).1, pin.1), "{what}: it stands at {:?} and not at {pin:?}", at(s));
    assert_eq!(rows_from(s, 1), 1, "{what}");
    assert!(formula(s, 1, "AlignLeft").is_some_and(|f| f.ends_with("-Connections.X1")), "{what}: {:?}", formula(s, 1, "AlignLeft"));
    let pins = ["PinX", "PinY"].map(|name| formula(s, 1, name));
    assert_eq!(pins, [Some("LocPinX+AlignLeft".to_owned()), Some("LocPinY+AlignMiddle-Height/2".to_owned())], "{what}");
    let line = value(s, 7, "PinX");
    assert!(near(point_x(s, 1, 0.5), line), "{what}: the point is at {} and the guide at {line}", point_x(s, 1, 0.5));
    run(s, "guide.move", json!({"id": 7, "at": line + 0.5}));
    assert!(near(at(s).0, pin.0 + 0.5) && near(at(s).1, pin.1), "{what}: the guide carries it on: {:?}", at(s));
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// What a file of the type `extension` keeps of the drawing.
fn opened_again(s: &mut Session, extension: &str) -> Session {
    let dir = Dir::new();
    let path = dir.path(&format!("held.{extension}"));
    run(s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    again
}

#[test]
fn a_file_s_shape_held_by_a_point_is_carried_by_a_page_that_grows_on_the_left() {
    // The page grows for a shape moved past its left edge and carries what is on it, the guide and the shape alike, so the shape keeps its place beside the guide, and its hold.
    let mut s = held_by_a_point_in_a_file();
    put(&mut s, vec![Build::new(101, 1.0, 1.0).pin(3.0, 8.0).build()]);
    run(&mut s, "page.auto_size", json!({"on": true}));
    run(&mut s, "shape.move", json!({"ids": [101], "dx": -4.5, "dy": 0.0}));
    let shift = value(&s, 7, "PinX") - 4.0;
    assert!(shift > 1.0, "the guide was carried: {shift}");
    for extension in ["diacraft", "vsdx"] {
        assert_still_held(&mut opened_again(&mut s, extension), (4.5 + shift, 3.0), extension);
    }
    assert_still_held(&mut s, (4.5 + shift, 3.0), "carried");
}

#[test]
fn a_file_s_shape_held_by_a_point_is_carried_by_a_page_that_grows_at_the_bottom_or_the_corner_and_gets_smaller_again() {
    // The guide is upright, so nothing but the cell of the shape's middle says how far up it stands.
    for (dx, dy) in [(0.0, -9.5), (-4.5, -9.5)] {
        let mut s = held_by_a_point_in_a_file();
        put(&mut s, vec![Build::new(101, 1.0, 1.0).pin(3.0, 8.0).build()]);
        run(&mut s, "page.auto_size", json!({"on": true}));
        run(&mut s, "shape.move", json!({"ids": [101], "dx": dx, "dy": dy}));
        let shift = (value(&s, 7, "PinX") - 4.0, value(&s, 7, "PinY"));
        assert!(shift.1 > 1.0 && (shift.0 > 1.0) == (dx < 0.0), "the guide was carried: {shift:?}");
        for extension in ["diacraft", "vsdx"] {
            assert_still_held(&mut opened_again(&mut s, extension), (4.5 + shift.0, 3.0 + shift.1), extension);
        }
        run(&mut s, "shape.move", json!({"ids": [101], "dx": -dx, "dy": -dy}));
        assert!(near(value(&s, 7, "PinX"), 4.0) && near(value(&s, 7, "PinY"), 0.0), "the guide is carried back");
        assert_still_held(&mut s, (4.5, 3.0), "smaller again");
    }
}

// ---- the pull itself, asked of the snap ---------------------------------------------------------------------------------------------------------------

fn guides_settings() -> SnapSettings {
    let mut s = SnapSettings::none();
    s.snap = true;
    s.guides = true;
    s
}

fn page_with_guides(at: &[f64]) -> Document {
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20")).build();
    for x in at {
        add_guide(&mut doc, 1, Axis::X, *x, 0).unwrap();
    }
    doc
}

fn drag(doc: &Document, r: Rect, own: &[(f64, f64)]) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    snap(doc, &page, &guides_settings(), &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: own })
}

#[test]
fn a_point_nearer_than_the_edge_pulls_and_an_edge_as_near_as_a_point_wins() {
    let doc = page_with_guides(&[4.0]);
    let r = Rect { x0: 3.97, y0: 3.0, x1: 4.97, y1: 4.0 };
    // The point is at 3.99, the edge at 3.97: the point is nearer, and the move is 0.01.
    let out = drag(&doc, r, &[(3.99, 3.5)]);
    assert!(near(out.dx, 0.01) && out.hits.iter().any(|h| h.target == Target::Guide && h.anchor == Anchor::Point), "{out:?}");
    // The point at the edge's own distance: the edge wins.
    let out = drag(&doc, r, &[(3.97, 3.5)]);
    assert!(near(out.dx, 0.03) && out.hits.iter().all(|h| h.anchor == Anchor::Low), "{out:?}");
    // Without a point of its own, the edge as before.
    let out = drag(&doc, r, &[]);
    assert!(near(out.dx, 0.03) && out.hits.iter().all(|h| h.anchor == Anchor::Low), "{out:?}");
}

#[test]
fn the_guides_switch_and_the_strength_govern_the_pull_of_a_point() {
    let doc = page_with_guides(&[4.0]);
    let r = Rect { x0: 2.0, y0: 3.0, x1: 3.0, y1: 4.0 };
    let page = SnapPage::read(&doc, 1).unwrap();
    let ask = |s: &SnapSettings| {
        snap(&doc, &page, s, &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: &[(3.9, 3.5)] })
    };
    assert!(near(ask(&guides_settings()).dx, 0.1));
    let mut off = guides_settings();
    off.guides = false;
    assert!(ask(&off).hits.is_empty());
    let mut weak = guides_settings();
    weak.strength.guides = 5;
    assert!(ask(&weak).hits.is_empty(), "0.1 inch is 9.6 pixels, and the pull is 5");
}

#[test]
fn the_pull_of_the_points_weighs_each_guide_against_each_point_within_the_caps() {
    // The work is counted, never timed: a guide and a point are a pair, at most MAX_GUIDES times MAX_OWN_POINTS of them for each query the snap makes.
    let guides: Vec<f64> = (0..200).map(|i| 1.0 + f64::from(i) * 0.05).collect();
    let doc = page_with_guides(&guides);
    let own: Vec<(f64, f64)> = (0..MAX_OWN_POINTS).map(|i| (3.0 + f64::from(u32::try_from(i).unwrap()) * 0.001, 3.5)).collect();
    let out = drag(&doc, Rect { x0: 3.0, y0: 3.0, x1: 4.0, y1: 4.0 }, &own);
    assert!(out.guide_pairs > 0 && out.guide_pairs <= MAX_LIBRARY_QUERIES * guides.len() * MAX_OWN_POINTS, "{}", out.guide_pairs);
    assert!(out.guide_pairs <= MAX_LIBRARY_QUERIES * MAX_GUIDES * MAX_OWN_POINTS);
}

// ---- a point on a guide and the other kinds, by the strengths ------------------------------------------------------------------------------------

/// A page with a guide at x 4 and a shape 20 of the box `shape`, where nothing else of it lines up with the rectangle of the tests: 2 by 1 inch at (3.47, 3), its connection point at
/// x 3.97, 0.03 inch from the guide.
fn page_with_guide_and_a_shape(shape: (f64, f64, f64, f64)) -> Document {
    let mut doc = page_of(vec![rect(20, shape)]);
    add_guide(&mut doc, 1, Axis::X, 4.0, 0).unwrap();
    doc
}

fn moved(s: &SnapSettings, doc: &Document, own: &[(f64, f64)]) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    let r = Rect { x0: 3.47, y0: 3.0, x1: 5.47, y1: 4.0 };
    snap(doc, &page, s, &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: own })
}

/// Guides on, the strengths of the guides, the points and the extensions as told, the handles of shapes and the dynamic grid as told.
fn strengths(guides: u16, points: u16, extensions: u16, handles: bool, dynamic_grid: bool) -> SnapSettings {
    let mut s = guides_settings();
    s.strength.guides = guides;
    s.strength.points = points;
    s.strength.extensions = extensions;
    s.snap_handles = handles;
    s.dynamic_grid = dynamic_grid;
    s
}

#[test]
fn the_pull_of_a_point_to_a_guide_wins_over_a_corner_in_reach_whatever_the_strengths_and_the_corner_gives_the_height() {
    // The rectangle's bottom right corner (5.47, 3) is 0.007 inch from the top left corner of the shape 20, under a pixel, and its connection point is 0.03 (2.9 pixels) from the guide. A
    // guide in reach goes first at any strengths, and the corner gives the height, where no guide runs. The points at 0 pull what lies on them, and the height stays.
    let doc = page_with_guide_and_a_shape((5.475, 1.0, 7.0, 2.995));
    let own = [(3.97, 3.5)];
    for (guides, points) in [(10, 10), (40, 3), (10, 40)] {
        let out = moved(&strengths(guides, points, 13, true, false), &doc, &own);
        assert!(near(out.dx, 0.03) && near(out.dy, -0.005), "Guides {guides} and Points {points}: {out:?}");
        let told: Vec<_> = out.hits.iter().map(|h| (h.target, h.axis, h.anchor)).collect();
        assert_eq!(told, [(Target::Guide, Some(Axis::X), Anchor::Point), (Target::Handle, Some(Axis::Y), Anchor::Low)], "{out:?}");
    }
    let out = moved(&strengths(40, 0, 13, true, false), &doc, &own);
    assert!(near(out.dx, 0.03) && near(out.dy, 0.0), "{out:?}");
    assert!(out.hits.iter().any(|h| h.target == Target::Guide && h.anchor == Anchor::Point && h.shape.is_some()), "{out:?}");
    // The guides at 2 pixels do not reach the point: the corner pulls both axes.
    let out = moved(&strengths(2, 10, 13, true, false), &doc, &own);
    assert!(out.hits.len() == 1 && out.hits[0].target == Target::Handle && near(out.dx, 0.005) && near(out.dy, -0.005), "{out:?}");
}

#[test]
fn a_guide_in_reach_wins_over_an_alignment_line_for_the_pull_of_a_point_whatever_the_strengths_and_out_of_reach_the_line_does() {
    // The rectangle's left side (3.47) is 0.1 inch (9.6 pixels) from the left side of the shape 20 at 3.37, and its point is 0.03 (2.9 pixels) from the guide. A guide stands above an
    // alignment line, and the point lands on the guide wherever it reaches: at the starting strengths, with the extensions at 40, with both moved by one factor and with the guides at 40.
    // Only the guides at 2, which do not reach it, leave the alignment line.
    let doc = page_with_guide_and_a_shape((3.37, 6.0, 4.37, 7.0));
    let own = [(3.97, 3.5)];
    for (guides, extensions) in [(10, 13), (10, 40), (20, 26), (40, 13)] {
        let out = moved(&strengths(guides, 10, extensions, false, true), &doc, &own);
        assert!(
            near(out.dx, 0.03) && out.hits.iter().any(|h| h.target == Target::Guide && h.anchor == Anchor::Point),
            "Guides {guides} and Extensions {extensions}: {out:?}"
        );
    }
    let out = moved(&strengths(2, 10, 13, false, true), &doc, &own);
    assert!(near(out.dx, -0.1) && out.hits.iter().all(|h| h.target == Target::Alignment), "{out:?}");
}

#[test]
fn the_guides_are_weighed_once_for_a_call_and_one_in_reach_costs_a_query_for_the_axis_it_leaves() {
    // One guide, and the box's two sides, its middle and its one point: four pairs, whatever the call asks. With the guide in reach the lines are asked, then the handles for the height. A
    // guide out of reach costs no query: the corner is the answer of the one a page with no guide takes.
    let with_guide = page_with_guide_and_a_shape((5.475, 1.0, 7.0, 2.995));
    let without = page_of(vec![rect(20, (5.475, 1.0, 7.0, 2.995))]);
    let asked = |guides: u16, doc: &Document| {
        let out = moved(&strengths(guides, 10, 13, true, false), doc, &[(3.97, 3.5)]);
        (out.queries, out.guide_pairs)
    };
    assert_eq!((asked(10, &with_guide), asked(2, &with_guide), asked(10, &without)), ((2, 4), (1, 4), (1, 0)));
}

#[test]
fn a_distribution_down_the_page_with_guides_leaves_a_file_s_shape_held_by_a_point_where_it_is_and_lets_go_of_that_guide() {
    // Shape 1 of the file is held to the upright guide by its connection point, 0.5 inch from its left side. A distribution down the page with guides holds each shape to a new level
    // guide by its middle. The hold across the page is no side's or middle's, so it is not made again: the shape stays where it is, and the upright guide carries it no more.
    let mut s = held_by_a_point_in_a_file();
    put(&mut s, vec![Build::new(101, 2.0, 1.0).pin(9.0, 5.0).build(), Build::new(102, 2.0, 1.0).pin(9.0, 9.0).build()]);
    let done = run(&mut s, "shape.distribute", json!({"ids": [1, 101, 102], "how": "middle", "guides": true}));
    assert_eq!(done["loose"], json!([]), "{done}");
    assert!(near(value(&s, 1, "PinX"), 4.5) && near(value(&s, 1, "PinY"), 3.0), "{} {}", value(&s, 1, "PinX"), value(&s, 1, "PinY"));
    assert!(formula(&s, 1, "AlignLeft").is_some_and(|f| !f.contains("Connections")), "{:?}", formula(&s, 1, "AlignLeft"));
    run(&mut s, "guide.move", json!({"id": 7, "at": 5.0}));
    assert!(near(value(&s, 1, "PinX"), 4.5), "the upright guide carries it no more: {}", value(&s, 1, "PinX"));
    assert_eq!(check_session(&s), Ok(()));
}
