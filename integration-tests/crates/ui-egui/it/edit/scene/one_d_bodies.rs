//! A shape of one dimension that is no connector is met inside a closed path of its own that shows a fill; a connector's line is met along its path alone, and a path with no fill lets the click through.

use diacraft_engine::doc::{Cell, CellAddr, Owner, Resolver, RowKey, SheetRef, Value};
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::edit::scene::Scene;
use egui::Modifiers;
use serde_json::json;

use super::hollow_sweep::{REACH, passed};
use crate::edit::text::editing::{drag_with, edit_window};
use crate::support::{Rest, Window, run_command};

/// A triangle in a box 2 by 2 whose lower left corner is at (`x`, 3), a shape of one dimension along its middle: the closed path `0,0 2,0 1,2 0,0`, its `FillPattern` and `ObjType`.
fn triangle(id: u32, x: f64, fill: &str, obj_type: &str) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id);
    for (cell, value) in [
        ("Width", 2.0),
        ("Height", 2.0),
        ("PinX", x + 1.0),
        ("PinY", 4.0),
        ("LocPinX", 1.0),
        ("LocPinY", 1.0),
        ("BeginX", x),
        ("BeginY", 4.0),
        ("EndX", x + 2.0),
        ("EndY", 4.0),
    ] {
        shape = shape.cell_u(cell, &value.to_string(), "IN");
    }
    shape = shape.cell("LinePattern", "1").cell("FillPattern", fill).cell("ObjType", obj_type);
    for (at, (kind, px, py)) in [("MoveTo", 0, 0), ("LineTo", 2, 0), ("LineTo", 1, 2), ("LineTo", 0, 0)].into_iter().enumerate() {
        let row = RowKey::Ix(u32::try_from(at + 1).unwrap());
        shape = shape.row_type("Geometry", Some(0), row.clone(), kind);
        shape = shape.row_cell("Geometry", Some(0), row.clone(), "X", &px.to_string()).row_cell("Geometry", Some(0), row, "Y", &py.to_string());
    }
    shape
}

/// What a click in the middle of each triangle of the page `shapes` meets: the triangle's `ID`, or nothing.
fn met_inside(shapes: Vec<ShapeBuilder>) -> Vec<Option<u32>> {
    let count = shapes.len();
    let page = shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    let doc = DocBuilder::new().page(1, page).build();
    let mut session = landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    let doc = session.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, session.revision()).unwrap();
    (0..count).map(|n| scene.hit((1.0 + 2.5 * f64::from(u32::try_from(n).unwrap()) + 1.0, 3.5), 0.02).map(|item| item.id)).collect()
}

/// The `x` of the `n`th triangle of a row.
fn place(n: u32) -> f64 {
    1.0 + 2.5 * f64::from(n)
}

#[test]
fn a_body_of_one_dimension_is_met_inside_where_it_shows_a_fill() {
    let stroked = triangle(4, place(3), "1", "0").set(CellAddr::in_section("Geometry", Some(0), "NoFill"), Cell::constant(Value::from_text("1")));
    let shapes = vec![triangle(1, place(0), "1", "0"), triangle(2, place(1), "4", "0"), triangle(3, place(2), "0", "0"), stroked];
    assert_eq!(met_inside(shapes), [Some(1), Some(2), None, None], "filled, a pattern, no fill, a path with no fill");
}

#[test]
fn a_connector_whose_route_closes_on_itself_stays_a_line_whatever_its_fill() {
    let marked = triangle(3, place(2), "1", "0").row_cell("User", None, RowKey::name("DiaCraftRoute"), "Value", "1");
    let shapes = vec![triangle(1, place(0), "1", "2"), triangle(2, place(1), "4", "2"), marked];
    assert_eq!(met_inside(shapes), [None, None, None], "ObjType 2 filled, ObjType 2 with a pattern, a route DiaCraft keeps");
}

fn drop_session(master: &str) -> diacraft_engine::Session {
    let mut session = landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    session.execute("shape.drop", &json!({"master": master, "page": page, "x": 5.5, "y": 4.25})).unwrap();
    session
}

/// Block arrows, a wall, a road, a pipe and arrowheads of one dimension: no closed figure of theirs lets a click through, and the middle of each but the arrowheads takes it.
#[test]
fn the_bodies_of_one_dimension_of_the_built_in_masters_are_met() {
    let masters = [
        ("connectors.1-d-single", true),
        ("blocks.1d-single", true),
        ("walls-shell-structure.wall", true),
        ("transportation-shapes.smart-road-1", true),
        ("dwv-fittings.pipe", true),
        ("connectors.double-arrowhead", false),
    ];
    for (master, middle) in masters {
        let session = drop_session(master);
        assert_eq!(passed(&session), Vec::<String>::new(), "{master}");
        if middle {
            let doc = session.document().unwrap();
            let page = doc.pages.get(0).unwrap();
            let id = page.shapes.iter().next_back().unwrap().id;
            let c = shape_corners(doc, page.id, id).unwrap();
            let at = ((c[0].0 + c[2].0) / 2.0, (c[0].1 + c[2].1) / 2.0);
            let scene = Scene::build(doc, page.id, session.revision()).unwrap();
            assert_eq!(scene.hit(at, REACH).map(|item| item.id), Some(id), "{master} at {at:?}");
        }
    }
}

/// The ends `BeginX`, `BeginY`, `EndX`, `EndY` of the shape `id`, in inches.
fn ends(w: &Window, id: u32) -> [f64; 4] {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let res = Resolver::new(doc);
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| {
        res.resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()?.number())).unwrap()
    })
}

/// A press on the end of a selected bar moves that end: the end handle comes before the inside of the bar.
#[test]
fn an_end_handle_of_a_selected_bar_takes_the_press_before_its_inside() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "timeline.block-timeline", "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let line = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    for (end, x) in [("begin", 1.0), ("end", 6.0)] {
        run_command(&mut w, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": x, "y": 5.0}, "page": page}));
    }
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    drag_with(&mut w, (6.0, 5.0), (6.0, 6.0), Modifiers::NONE);
    w.rest();
    let [bx, by, ex, ey] = ends(&w, line);
    assert!((bx - 1.0).abs() < 1.0e-6 && (by - 5.0).abs() < 1.0e-6, "the begin stays: ({bx}, {by})");
    assert!((ex - 6.0).abs() < 0.15 && (ey - 6.0).abs() < 0.15, "the end goes with the pointer: ({ex}, {ey})");
    assert_eq!(w.state().ui_panics(), 0);
}
