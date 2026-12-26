//! What Right Angle, Straight, Curved and Reset Connector write and are called in Undo, and that a connector made straight, whose `ShapeRouteStyle` is then 16, goes on
//! following its boxes as the straight line between its ends, in the session and in the drawing saved and opened again.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, SectionKey, SheetRef, Value as CellValue};
use diacraft_engine::Session;
use diacraft_engine::draw::{PathStyle, connector_path, connector_style};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_style::{cell, page_cell, z_pair};
use crate::draw::shapes::edit::{doc, geometry, num};
use crate::draw::shapes::edit_foreign::{Dir, box_master};
use crate::support::odg_build::{Drawing, id_of as id_named, open_drawing, rect};
use crate::{check_session, run};

/// How far a corner may be from where it is wanted: a file writes a place to a few decimals.
const NEAR: f64 = 2.0e-3;

/// The rows of a file's connector from (3, 2) to (7, 5), in its own upright frame of 4 by 3: a way with a level, an upright and a level leg.
const BENT: &str = r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="3"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="4"/><Cell N="Y" V="3"/></Row>"#;

/// An arc from the one end to the other.
const ARC: &str = r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="ArcTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="3"/><Cell N="A" V="0.5" U="DL"/></Row>"#;

/// The straight line between the ends, in numbers.
const LINE: &str =
    r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="3"/></Row>"#;

/// The same line in formulas, which follow the ends by themselves.
const LINE_BY_FORMULA: &str = r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="4" F="Width*1"/><Cell N="Y" V="3" F="Height*1"/></Row>"#;

type P = (f64, f64);

/// Boxes 1 at (2, 2) and 2 at (8, 5), each 2 by 1 with a point on every side, and connector 3 of another program from the right of 1 to the left of 2, which holds `ShapeRouteStyle`
/// `style` and the `Geometry` rows `rows`. Its frame is upright, as wide and as high as the way between its ends.
fn file_wire(style: u32, rows: &str) -> (Session, Dir) {
    let boxes = [(1, 2.0, 2.0), (2, 8.0, 5.0)]
        .map(|(id, x, y)| shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#)))
        .concat();
    let end_of = |to: u32, ix: u32| format!("PAR(PNT(Sheet.{to}!Connections.X{ix},Sheet.{to}!Connections.Y{ix}))");
    let (begin, end) = (end_of(1, 1), end_of(2, 2));
    let wire = shape(
        3,
        &format!(
            r#"<Cell N="BeginX" V="3" F="{begin}"/><Cell N="BeginY" V="2" F="{begin}"/><Cell N="EndX" V="7" F="{end}"/><Cell N="EndY" V="5" F="{end}"/>
<Cell N="PinX" V="5" F="GUARD((BeginX+EndX)*0.5)"/><Cell N="PinY" V="3.5" F="GUARD((BeginY+EndY)*0.5)"/><Cell N="Width" V="4" F="GUARD(EndX-BeginX)"/>
<Cell N="Height" V="3" F="GUARD(EndY-BeginY)"/><Cell N="LocPinX" V="2" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="1.5" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0"/>
<Cell N="ObjType" V="2"/><Cell N="ShapeRouteStyle" V="{style}"/><Cell N="ConLineRouteExt" V="1"/><Cell N="LinePattern" V="1"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>{rows}</Section>"#
        ),
    );
    let connects = r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>
<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="Connections.X2" ToPart="101"/>"#;
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#)
        .shapes(&format!("{boxes}{wire}"))
        .connects(connects);
    let dir = Dir::new();
    let path = dir.path("in.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    (opened(&path), dir)
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The page, its one connector and the shape the connector ends on.
fn wire_of(d: &Document) -> (u32, u32, u32) {
    let page = d.pages.get(0).unwrap();
    let end = page.connects.iter().find(|c| c.from_cell.as_deref() == Some("EndX")).expect("the connector ends on a shape");
    (page.id, end.from_sheet, end.to_sheet)
}

/// Holds the connector to the straight line from `from` to `to`.
fn assert_line(s: &Session, from: P, to: P, what: &str) {
    let (page, wire, _) = wire_of(doc(s));
    let found = connector_path(doc(s), page, wire).expect("the connector draws a path of lines");
    let near = |a: P, b: P| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR;
    assert!(matches!(found.points.as_slice(), [a, b] if near(*a, from) && near(*b, to)), "{what}: {:?}, not {from:?} to {to:?}", found.points);
    assert_eq!(found.style, PathStyle::Straight, "{what}: what it draws");
}

/// Moves the shape the connector ends on.
fn move_far_box(s: &mut Session, (dx, dy): P) {
    let (page, _, far) = wire_of(doc(s));
    run(s, "shape.move", json!({"page": page, "ids": [far], "dx": dx, "dy": dy}));
}

fn saved_and_opened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    opened(&path)
}

/// `ConFixedCode`, `ShapeRouteStyle` and `ConLineRouteExt` of a connector, 0 where it holds none.
fn cells(d: &Document, wire: u32) -> [f64; 3] {
    ["ConFixedCode", "ShapeRouteStyle", "ConLineRouteExt"].map(|name| cell(d, wire, name).unwrap_or(0.0))
}

fn next_undo(s: &Session) -> &str {
    s.history().and_then(|h| h.next_undo_label()).expect("an undo step")
}

/// A leg is moved by hand before each command and the command undone after it. The leg does not stay where it was put: a command that routes gives the
/// route of the style.
#[test]
fn each_connector_command_writes_the_cells_and_takes_the_undo_name_that_were_read() {
    type Row<'a> = (&'a str, Value, &'a str, [f64; 3], &'a [&'a str]);
    let (mut s, _, _, c) = z_pair();
    run(&mut s, "connector.edit_path", json!({"id": c, "leg": 1, "to": 7.0}));
    assert_eq!(cells(doc(&s), c), [3.0, 0.0, 0.0], "before");
    let before = doc(&s).clone();
    let legs = ["MoveTo", "LineTo", "LineTo", "LineTo"];
    let table: [Row<'_>; 4] = [
        ("connector.style", json!({"style": "right_angle", "ids": [c]}), "Right-Angle Connector", [0.0, 1.0, 1.0], &legs),
        ("connector.style", json!({"style": "straight", "ids": [c]}), "Straight Connector", [0.0, 16.0, 1.0], &["MoveTo", "LineTo"]),
        ("connector.style", json!({"style": "curved", "ids": [c]}), "Curved Connector", [0.0, 1.0, 2.0], &["MoveTo", "NURBSTo"]),
        ("connector.reset", json!({"ids": [c]}), "Reroute Connector", [0.0, 0.0, 0.0], &legs),
    ];
    for (command, params, name, want, rows) in table {
        run(&mut s, command, params);
        assert_eq!(cells(doc(&s), c), want, "{name}: the connector's cells");
        assert_eq!(geometry(doc(&s), c).iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), rows, "{name}: its rows");
        assert_eq!(page_cell(doc(&s), "RouteStyle").unwrap_or(0.0), 0.0, "{name}: the page's style");
        assert_eq!(next_undo(&s), name);
        assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], name);
        assert_eq!(doc(&s), &before, "{name}: one step");
    }
}

/// Straight Lines for the page takes the code and the name of Straight Lines for connectors. The styles the menu has not keep "Connector style".
#[test]
fn the_pages_default_style_keeps_its_code_and_its_name() {
    let (mut s, _, _, c) = z_pair();
    run(&mut s, "connector.style", json!({"style": "straight"}));
    assert_eq!((page_cell(doc(&s), "RouteStyle"), page_cell(doc(&s), "LineRouteExt")), (Some(16.0), Some(1.0)));
    assert_eq!(next_undo(&s), "Straight Connector");
    run(&mut s, "connector.style", json!({"style": "tree"}));
    assert_eq!((page_cell(doc(&s), "RouteStyle"), next_undo(&s)), (Some(7.0), "Connector style"));
    run(&mut s, "connector.style", json!({"style": "tree", "ids": [c]}));
    assert_eq!(next_undo(&s), "Connector style");
}

/// A file's connector that follows the page is drawn straight by Straight Lines with nothing selected, and goes with its box afterwards, whatever it holds in `ConFixedCode`. A route that is held
/// is left as it is by the choice, and then follows its ends square.
#[test]
fn a_files_connector_that_follows_the_page_takes_straight_lines_and_goes_with_its_box() {
    for mode in ["freely", "as_needed", "never", "on_crossover"] {
        let (mut s, dir) = file_wire(0, BENT);
        run(&mut s, "connector.reroute", json!({"ids": [3], "mode": mode}));
        let was = geometry(doc(&s), 3);
        let said = run(&mut s, "connector.style", json!({"style": "straight"}));
        let free = mode == "freely";
        assert_eq!(said["styled"], json!(u32::from(free)), "{mode}: {said}");
        let ends_at = |s: &Session, from: P, to: P, what: &str| {
            if free {
                assert_line(s, from, to, what);
            } else {
                let (page, wire, _) = wire_of(doc(s));
                let found = connector_path(doc(s), page, wire).expect("a path of lines");
                let near = |a: P, b: P| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR;
                let (first, last) = (found.points.first().copied().unwrap(), found.points.last().copied().unwrap());
                assert!(near(first, from) && near(last, to), "{what}: {:?}, not from {from:?} to {to:?}", found.points);
                assert_eq!(found.points.len(), 4, "{what}: the corners stay, {:?}", found.points);
            }
        };
        if !free {
            assert_eq!(geometry(doc(&s), 3), was, "{mode}: the held route stays");
        }
        ends_at(&s, (3.0, 2.0), (7.0, 5.0), &format!("{mode}, chosen"));
        move_far_box(&mut s, (1.0, -2.0));
        ends_at(&s, (3.0, 2.0), (8.0, 3.0), &format!("{mode}, moved"));
        let mut s = saved_and_opened(&mut s, &dir, "again.vsdx");
        move_far_box(&mut s, (0.0, 4.0));
        ends_at(&s, (3.0, 2.0), (8.0, 7.0), &format!("{mode}, opened again and moved"));
        assert_eq!(check_session(&s), Ok(()), "{mode}");
    }
}

/// A file's connector with a path of its own, on a page with no style, keeps its path when Right Angle is chosen: the look is the same.
#[test]
fn a_choice_that_draws_no_other_look_keeps_a_files_own_path() {
    let (mut s, _dir) = file_wire(0, BENT);
    let was = geometry(doc(&s), 3);
    let said = run(&mut s, "connector.style", json!({"style": "right_angle"}));
    assert_eq!((said["styled"].as_u64(), said["default_changed"].as_bool()), (Some(0), Some(true)), "{said}");
    assert_eq!(geometry(doc(&s), 3), was);
}

#[test]
fn a_connector_made_straight_follows_its_box_and_so_does_the_drawing_opened_again_in_each_format() {
    // draw.io knows a straight edge by its style alone, so its reader gives such a connector the code 2.
    for (ext, code) in [("diacraft", 16.0), ("vsdx", 16.0), ("odg", 16.0), ("drawio", 2.0)] {
        let (mut s, _, _, c) = z_pair();
        run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
        assert_line(&s, (3.75, 4.0), (8.25, 6.0), "made straight");
        let dir = Dir::new();
        let mut s = saved_and_opened(&mut s, &dir, &format!("first.{ext}"));
        let (page, wire, _) = wire_of(doc(&s));
        let held = connector_style(doc(&s), page, wire).unwrap();
        assert_eq!((f64::from(held.route.code()), held.own), (code, true), "{ext}: the style in the file");
        move_far_box(&mut s, (0.5, -3.0));
        assert_line(&s, (3.75, 4.0), (8.75, 3.0), &format!("{ext}, opened and moved"));
        let mut s = saved_and_opened(&mut s, &dir, &format!("second.{ext}"));
        assert_line(&s, (3.75, 4.0), (8.75, 3.0), &format!("{ext}, saved after the move"));
        move_far_box(&mut s, (-0.5, 2.0));
        assert_line(&s, (3.75, 4.0), (8.25, 5.0), &format!("{ext}, moved again"));
    }
}

#[test]
fn a_connector_of_another_program_made_straight_follows_its_box_whatever_its_reroute_setting() {
    for mode in ["freely", "as_needed", "never", "on_crossover"] {
        for ext in ["vsdx", "odg"] {
            let what = format!("{mode}, {ext}");
            let (mut s, dir) = file_wire(1, BENT);
            run(&mut s, "connector.style", json!({"style": "straight", "ids": [3]}));
            assert_eq!(cells(doc(&s), 3), [0.0, 16.0, 1.0], "{what}");
            run(&mut s, "connector.reroute", json!({"ids": [3], "mode": mode}));
            move_far_box(&mut s, (1.0, -2.0));
            assert_line(&s, (3.0, 2.0), (8.0, 3.0), &format!("{what}, moved"));
            let mut s = saved_and_opened(&mut s, &dir, &format!("again.{ext}"));
            move_far_box(&mut s, (0.0, 4.0));
            assert_line(&s, (3.0, 2.0), (8.0, 7.0), &format!("{what}, opened again and moved"));
            assert_eq!(check_session(&s), Ok(()), "{what}");
        }
    }
}

/// A file's connector of the code 16 that is one straight leg is what Straight leaves, so it goes with its box; the formulas of a line that follows by itself stay.
#[test]
fn a_files_straight_line_of_code_16_goes_with_its_box() {
    let (mut s, _dir) = file_wire(16, LINE);
    move_far_box(&mut s, (1.0, -2.0));
    assert_line(&s, (3.0, 2.0), (8.0, 3.0), "in numbers");
    let (mut s, _dir) = file_wire(16, LINE_BY_FORMULA);
    move_far_box(&mut s, (1.0, -2.0));
    assert_line(&s, (3.0, 2.0), (8.0, 3.0), "in formulas");
    let sheet = SheetRef::Shape(doc(&s).find_shape(Owner::Page(1), 3).unwrap());
    let resolver = Resolver::new(doc(&s));
    let rows = resolver.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap();
    let last = rows.last().unwrap().cells.iter().find(|(name, _)| name.as_str() == "X").and_then(|(_, found)| found.value.cell?.formula.text());
    assert_eq!(last, Some("Width*1"), "the line's own formula");
    let own = doc(&s).page(1).unwrap().shapes.iter().find(|shape| shape.id == 3).unwrap();
    assert!(own.sheet.cell("TextBkgnd").is_none(), "no route was made, which would have placed a label");
}

#[test]
fn a_files_line_of_code_16_that_goes_with_its_box_has_nothing_of_its_label_written() {
    let (mut s, _dir) = file_wire(16, LINE);
    run(&mut s, "shape.set_text", json!({"id": 3, "text": "words"}));
    let label = |s: &Session| {
        let own = doc(s).page(1).unwrap().shapes.iter().find(|shape| shape.id == 3).unwrap();
        ["TextBkgnd", "TxtAngle", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY"].map(|name| own.sheet.cell(name).cloned())
    };
    let was = label(&s);
    move_far_box(&mut s, (1.0, -2.0));
    assert_line(&s, (3.0, 2.0), (8.0, 3.0), "moved");
    assert_eq!(label(&s), was);
}

/// A file's connector of the code 16 with an arc keeps the arc. One of straight pieces that bends is drawn as the straight line that its style asks for once its box moves.
#[test]
fn a_files_connector_of_code_16_keeps_an_arc_and_loses_its_bends() {
    let (mut s, _dir) = file_wire(16, ARC);
    let was = geometry(doc(&s), 3);
    move_far_box(&mut s, (1.0, -2.0));
    assert_eq!((num(doc(&s), 3, "EndX"), num(doc(&s), 3, "EndY")), (8.0, 3.0), "the end follows its box");
    assert_eq!(geometry(doc(&s), 3), was, "the rows are the file's");
    let (mut s, _dir) = file_wire(16, BENT);
    assert_eq!(run(&mut s, "connector.path", json!({"id": 3}))["style"], "centre_to_centre");
    move_far_box(&mut s, (1.0, -2.0));
    assert_line(&s, (3.0, 2.0), (8.0, 3.0), "bent");
}

/// `connector.path` says what is drawn, and beside it the code the connector holds.
#[test]
fn a_connector_made_straight_is_said_to_be_straight() {
    let (mut s, _, _, c) = z_pair();
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    let said = run(&mut s, "connector.path", json!({"id": c}));
    assert_eq!((said["style"].as_str(), said["route_style"]["code"].as_u64()), (Some("straight"), Some(16)), "{said}");
}

/// A drawing made before Straight wrote 16 holds a 2. (The cells are put in as a file holds them: `sheet.set_cell` makes no route cell on a connector that has none.)
#[test]
fn an_older_drawings_straight_connector_stays_straight_and_straight_gives_it_the_new_code() {
    let (mut s, _, b, c) = z_pair();
    s.edit("test: an older drawing", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), c).unwrap());
        for (name, value) in [("ShapeRouteStyle", "2"), ("ConLineRouteExt", "1")] {
            d.counted_mut(&at).unwrap().set_cell(&CellAddr::direct(name), Cell::constant(CellValue::from_text(value))).unwrap();
        }
        Ok(())
    })
    .unwrap();
    run(&mut s, "connector.reset", json!({"ids": [c]}));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": -3.0}));
    assert_line(&s, (3.75, 4.0), (9.25, 3.0), "code 2, moved");
    assert_eq!(cells(doc(&s), c), [0.0, 2.0, 1.0]);
    assert_eq!(run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}))["styled"], 1);
    assert_eq!(cells(doc(&s), c), [0.0, 16.0, 1.0]);
    assert_line(&s, (3.75, 4.0), (9.25, 3.0), "code 16");
}

/// In an `.odg` drawing the ends on whole shapes go where LibreOffice puts those of a straight connector, whichever of the two codes says straight. (The boxes stand
/// too close together, left and right, for a right-angle connector to go across between them.)
#[test]
fn an_odg_drawings_straight_connector_has_its_ends_where_a_straight_one_has_them() {
    let ends = |code: Option<&str>| -> [f64; 4] {
        let dir = crate::support::odg_build::Dir::new();
        let boxes = [rect("A", (2.0, 12.0, 5.0, 2.5), ""), rect("B", (7.5, 4.0, 5.0, 2.5), "")].concat();
        let mut s = open_drawing(&dir, &Drawing::new().page(&boxes));
        let (a, b) = (id_named(doc(&s), 0, "A"), id_named(doc(&s), 0, "B"));
        let page = doc(&s).pages.get(0).unwrap().id;
        let wire = run(&mut s, "connector.add", json!({"page": page, "from": {"id": a}, "to": {"id": b}}))["id"].clone();
        run(&mut s, "connector.style", json!({"page": page, "style": "straight", "ids": [wire]}));
        if let Some(code) = code {
            run(&mut s, "sheet.set_cell", json!({"page": page, "id": wire, "cell": "ShapeRouteStyle", "formula": code}));
        }
        run(&mut s, "shape.move", json!({"page": page, "ids": [b], "dx": 0.0, "dy": 0.5}));
        let sheet = SheetRef::Shape(doc(&s).find_shape(Owner::Page(page), wire_of(doc(&s)).1).unwrap());
        let resolver = Resolver::new(doc(&s));
        ["BeginX", "BeginY", "EndX", "EndY"]
            .map(|name| resolver.resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap())
    };
    let (straight, right_angle, made) = (ends(Some("2")), ends(Some("1")), ends(None));
    assert_ne!(straight, right_angle, "the fixture: the two kinds have their ends at other places");
    assert_eq!(made, straight);
}
