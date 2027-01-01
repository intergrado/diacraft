//! Design, Connectors with nothing selected: the choice is the page's, the connectors that have no style of their own take the new look at once
//! in one undo step, and the connectors that hold a style, a hand edit or a locked place keep their routes.

mod connector_master_routes;
mod flow_turns;
mod free_ends;
mod least_step;
mod new_page_lengths;
mod round_one_shape;
mod tree_lines;
mod turns;
mod two_free_ends;

use std::collections::BTreeSet;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{PathStyle, StyleChoice, connector_path, page_style};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_style::cell;
use crate::draw::container::lanes::swimlane::made;
use crate::draw::route::route_settings::put_page;
use crate::draw::shapes::edit::{doc, drop_shape, geometry, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{Snapshot, check_session, run, snapshot};

fn number(d: &Document, sheet: &SheetRef, name: &str) -> f64 {
    Resolver::new(d).resolve(sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn page_number(d: &Document, name: &str) -> f64 {
    number(d, &SheetRef::Page(1), name)
}

/// The kinds of the rows of connector `id`.
fn kinds(d: &Document, id: u32) -> Vec<String> {
    geometry(d, id).into_iter().map(|row| row.0).collect()
}

/// Whether the rows of connector `id` draw what `style` says: one straight leg, one curve, or legs that turn.
fn draws(d: &Document, id: u32, style: &str) -> bool {
    let kinds = kinds(d, id);
    match style {
        "straight" => kinds == ["MoveTo", "LineTo"],
        "curved" => kinds == ["MoveTo", "NURBSTo"],
        _ => kinds.len() > 2 && kinds.iter().skip(1).all(|kind| kind == "LineTo"),
    }
}

/// A snapshot as the document and its history have it: a call that changes nothing still has its place in the journal.
fn quiet(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

/// Every cell of the page's own sheet but the two the menu writes.
fn other_page_cells(d: &Document) -> Vec<(String, Cell)> {
    let sheet = &d.page(1).unwrap().sheet;
    sheet
        .cells
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "RouteStyle" | "LineRouteExt"))
        .map(|(name, found)| (name.as_str().to_owned(), found.clone()))
        .collect()
}

/// A new Basic Flowchart page (`RouteStyle` 6, as the reference's page read) with three boxes and two connectors, each glued to two whole boxes and with no style of its own.
fn flowchart() -> (Session, [u32; 3], [u32; 2]) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    assert_eq!(doc(&s).pages.get(0).unwrap().id, 1, "the helpers read page 1");
    let boxes = [(2.0, 8.0), (5.0, 6.0), (7.0, 3.0)].map(|(x, y)| drop_shape(&mut s, "legacy.rectangle", x, y));
    let [a, b, c] = boxes;
    let wires = [(a, b), (b, c)].map(|(from, to)| id_of(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))));
    (s, boxes, wires)
}

/// Straight Lines, then Curved Lines, then Right Angle, with nothing selected.
#[test]
fn a_choice_with_nothing_selected_is_the_pages_and_its_connectors_take_it_in_one_step() {
    let (mut s, _, wires) = flowchart();
    let jumps = page_number(doc(&s), "LineJumpStyle");
    let choices = [
        ("straight", (16.0, 1.0), "Straight Connector"),
        ("curved", (1.0, 2.0), "Curved Connector"),
        ("right_angle", (1.0, 1.0), "Right-Angle Connector"),
    ];
    for (style, cells, step) in choices {
        let was = snapshot(&s);
        let before = was.document.clone().unwrap();
        let said = run(&mut s, "connector.style", json!({"style": style}));
        assert_eq!(said, json!({"page": 1, "style": style, "styled": 2, "default_changed": true}), "{style}");
        let d = doc(&s);
        assert_eq!((page_number(d, "RouteStyle"), page_number(d, "LineRouteExt")), cells, "{style}: the page");
        for wire in wires {
            assert!(draws(d, wire, style), "{style}: connector {wire} draws {:?}", kinds(d, wire));
            assert_eq!((cell(d, wire, "ShapeRouteStyle"), cell(d, wire, "ConLineRouteExt")), (None, None), "{style}: {wire} still follows");
        }
        assert_eq!(other_page_cells(d), other_page_cells(&before), "{style}: no other cell of the page");
        assert_eq!(page_number(d, "LineJumpStyle"), jumps, "{style}");
        assert_eq!(snapshot(&s).undo_steps, was.undo_steps + 1, "{style}: one step");
        assert_eq!(snapshot(&s).next_undo.as_deref(), Some(step), "{style}");
        let after = doc(&s).clone();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &before, "{style}: one undo takes the page and the connectors back");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(doc(&s), &after, "{style}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn corners_placed_by_hand_stay_while_the_other_connector_takes_the_choice() {
    for style in ["straight", "curved"] {
        let (mut s, _, [first, second]) = flowchart();
        let points: Vec<[f64; 2]> = serde_json::from_value(run(&mut s, "connector.path", json!({"id": first}))["points"].clone()).unwrap();
        let [from, to] = [points[1], points[2]];
        let line = if (from[0] - to[0]).abs() < 1.0e-6 { from[0] + 0.5 } else { from[1] + 0.5 };
        run(&mut s, "connector.edit_path", json!({"id": first, "leg": 1, "to": line}));
        let by_hand = geometry(doc(&s), first);
        let said = run(&mut s, "connector.style", json!({"style": style}));
        assert_eq!(said["styled"], json!(1), "{style}: {said}");
        assert_eq!(geometry(doc(&s), first), by_hand, "{style}: the corners stay");
        assert_eq!(cell(doc(&s), first, "ConFixedCode"), Some(3.0), "{style}");
        assert!(draws(doc(&s), second, style), "{style}: {:?}", kinds(doc(&s), second));
    }
}

#[test]
fn a_connector_drawn_after_the_choice_is_drawn_the_same_way_and_goes_with_its_shapes() {
    for style in ["straight", "curved", "right_angle"] {
        let (mut s, [a, _, c], _) = flowchart();
        run(&mut s, "connector.style", json!({"style": style}));
        let new = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": c}})));
        assert!(draws(doc(&s), new, style), "{style}: {:?}", kinds(doc(&s), new));
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.5, "dy": -1.0}));
        assert!(draws(doc(&s), new, style), "{style} after a move: {:?}", kinds(doc(&s), new));
    }
}

#[test]
fn a_choice_that_draws_no_other_look_writes_the_page_and_routes_nothing() {
    // A page with no style draws right angles already, so Right Angle changes the page's cells and no route.
    let mut s = crate::blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let before = geometry(doc(&s), c);
    let said = run(&mut s, "connector.style", json!({"style": "right_angle"}));
    assert_eq!(said, json!({"page": 1, "style": "right_angle", "styled": 0, "default_changed": true}));
    assert_eq!((page_number(doc(&s), "RouteStyle"), page_number(doc(&s), "LineRouteExt")), (1.0, 1.0));
    assert_eq!(geometry(doc(&s), c), before);
    // The same choice again changes nothing and is no undo step.
    let was = quiet(&s);
    let said = run(&mut s, "connector.style", json!({"style": "right_angle"}));
    assert_eq!(said, json!({"page": 1, "style": "right_angle", "styled": 0, "default_changed": false}));
    assert_eq!(quiet(&s), was);
}

#[test]
fn both_codes_of_straight_on_a_page_mark_the_straight_row() {
    for code in ["2", "16"] {
        let mut s = crate::blank_session();
        put_page(&mut s, "RouteStyle", code);
        assert_eq!(page_style(doc(&s), 1), StyleChoice::Straight, "{code}");
        assert_eq!(run(&mut s, "page.layout", json!({}))["connector_style"], "straight", "{code}");
    }
    let mut s = crate::blank_session();
    run(&mut s, "connector.style", json!({"style": "straight"}));
    assert_eq!(page_style(doc(&s), 1), StyleChoice::Straight, "after the choice");
}

#[test]
fn a_page_with_lanes_takes_the_choice_and_nothing_but_its_connectors_changes() {
    let (mut s, _) = made("horizontal");
    let a = drop_shape(&mut s, "legacy.rectangle", 2.5, 7.25);
    let b = drop_shape(&mut s, "legacy.rectangle", 5.5, 5.75);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let others =
        |d: &Document| -> Vec<Shape> { d.page(1).unwrap().shapes.iter().filter(|shape| shape.id != c).map(|shape| (**shape).clone()).collect() };
    for style in ["straight", "curved", "right_angle"] {
        let before = others(doc(&s));
        run(&mut s, "connector.style", json!({"style": style}));
        assert!(draws(doc(&s), c, style), "{style}: {:?}", kinds(doc(&s), c));
        assert_eq!(others(doc(&s)), before, "{style}: the lanes, the frame and the boxes");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The connectors of page 1, by the glue that names them.
fn connectors(d: &Document) -> BTreeSet<u32> {
    d.page(d.pages.get(0).unwrap().id).unwrap().connects.iter().map(|c| c.from_sheet).collect()
}

/// Holds every connector of the drawing to one straight leg from its begin to its end.
fn assert_straight(s: &Session, what: &str) {
    let d = doc(s);
    let page = d.pages.get(0).unwrap().id;
    let wires = connectors(d);
    assert_eq!(wires.len(), 2, "{what}: two connectors");
    for wire in wires {
        let found = connector_path(d, page, wire).expect("a path of lines");
        assert_eq!((found.style, found.points.len()), (PathStyle::Straight, 2), "{what}: connector {wire} {:?}", found.points);
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), wire).unwrap());
        let ends = [["BeginX", "BeginY"], ["EndX", "EndY"]].map(|[x, y]| (number(d, &sheet, x), number(d, &sheet, y)));
        for (point, end) in found.points.iter().zip(ends) {
            assert!(
                (point.0 - end.0).abs() < 2.0e-3 && (point.1 - end.1).abs() < 2.0e-3,
                "{what}: connector {wire} {:?}, not {ends:?}",
                found.points
            );
        }
    }
}

#[test]
fn a_page_set_straight_keeps_its_connectors_straight_in_every_format() {
    for ext in ["diacraft", "vsdx", "odg", "drawio"] {
        let (mut s, _, _) = flowchart();
        run(&mut s, "connector.style", json!({"style": "straight"}));
        assert_straight(&s, ext);
        let dir = Dir::new();
        let path = dir.path(&format!("page.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        assert_straight(&s, &format!("{ext}, opened"));
        let (page, box_id) = {
            let d = doc(&s);
            let page = d.pages.get(0).unwrap().id;
            let box_id = d.page(page).unwrap().connects.iter().find(|c| c.from_cell.as_deref() == Some("EndX")).unwrap().to_sheet;
            (page, box_id)
        };
        run(&mut s, "shape.move", json!({"page": page, "ids": [box_id], "dx": 0.5, "dy": -1.0}));
        assert_straight(&s, &format!("{ext}, opened and moved"));
    }
}

/// A drawing of `count` connectors of ours with free ends, each a Z of three legs and with no style of its own.
fn crowd(count: u32) -> Vec<u8> {
    let shapes: String = (0..count)
        .map(|n| {
            let (x, y) = (1.0 + f64::from(n % 100) * 1.4, 1.0 + f64::from(n / 100) * 0.8);
            shape(
                100 + n,
                &format!(
                    r#"<Cell N="BeginX" V="{x}"/><Cell N="BeginY" V="{y}"/><Cell N="EndX" V="{ex}"/><Cell N="EndY" V="{ey}"/>
<Cell N="PinX" V="{px}"/><Cell N="PinY" V="{py}"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.25"/><Cell N="Angle" V="0"/>
<Cell N="ObjType" V="2"/><Section N="User"><Row N="DiaCraftRoute"><Cell N="Value" V="1"/></Row></Section>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="0.5"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="0.5"/><Cell N="Y" V="0.5"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="1"/><Cell N="Y" V="0.5"/></Row></Section>"#,
                    ex = x + 1.0,
                    ey = y + 0.5,
                    px = x + 0.5,
                    py = y + 0.25,
                ),
            )
        })
        .collect();
    let page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="145"/><Cell N="PageHeight" V="45"/>"#).shapes(&shapes);
    VsdxBuilder::new().page(page).build()
}

/// How long each choice takes on 5,000 connectors: read by a person, and nothing asserts it.
#[test]
#[ignore = "timed: cargo nextest run -p diacraft-engine --test it --run-ignored only page_style"]
fn a_choice_on_a_page_of_5_000_connectors_timed() {
    let dir = Dir::new();
    let path = dir.path("crowd.vsdx");
    std::fs::write(&path, crowd(5_000)).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    for style in ["straight", "curved", "right_angle"] {
        let steps = snapshot(&s).undo_steps;
        let start = std::time::Instant::now();
        let said: Value = run(&mut s, "connector.style", json!({"style": style}));
        eprintln!("5,000 connectors, {style}: {:?}", start.elapsed());
        assert_eq!(said["styled"], json!(5_000), "{style}");
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{style}: one step");
    }
    let start = std::time::Instant::now();
    run(&mut s, "edit.undo", json!({}));
    eprintln!("5,000 connectors, undo: {:?}", start.elapsed());
}
