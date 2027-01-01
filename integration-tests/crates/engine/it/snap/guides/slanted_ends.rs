//! A line's end on a guide that is neither level nor upright: it goes to the foot of the square line from where it was let go, glued to a connection
//! point that the glue adds to the guide and that goes with the last end. Lengths are paper inches.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn near_p(a: (f64, f64), b: (f64, f64), by: f64) -> bool {
    (a.0 - b.0).abs() < by && (a.1 - b.1).abs() < by
}

/// The drawing as it is, to compare with what an Undo brings back.
fn drawing(s: &Session) -> Document {
    s.document().unwrap().clone()
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(first_page(s)), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn end(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "EndX"), value(s, id, "EndY"))
}

fn begin(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "BeginX"), value(s, id, "BeginY"))
}

/// The rows from line `id`: the cell, its part, the shape, its cell and its part.
fn rows(s: &Session, id: u32) -> Vec<(String, u32, u32, String, u32)> {
    let page = s.document().unwrap().page(first_page(s)).unwrap();
    let text = |t: Option<&str>| t.unwrap_or("").to_owned();
    let from = page.connects.iter().filter(|c| c.from_sheet == id);
    from.map(|c| (text(c.from_cell.as_deref()), c.from_part.unwrap_or(0), c.to_sheet, text(c.to_cell.as_deref()), c.to_part.unwrap_or(0))).collect()
}

/// The connection points the guide itself holds: the formula and the value of `X` and of `Y`.
fn points(s: &Session, g: u32) -> Vec<[(Option<String>, f64); 2]> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(first_page(s)), g).unwrap();
    let sheet = &doc.shape(&at).unwrap().sheet;
    let sections = sheet.sections.iter().filter(|section| section.name.as_str() == "Connection");
    let cell = |row: &diacraft_doc::Row, name: &str| {
        let cell = row.cells.get(name).unwrap();
        (cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(|v| v.number()).unwrap_or(f64::NAN))
    };
    sections.flat_map(|section| section.rows.iter()).map(|row| ["X", "Y"].map(|name| cell(row, name))).collect()
}

/// A guide through (4.25, 5) at 30 degrees, and a line from (2, 8) to (7, 8). → (session, guide, line).
fn guide_and_line() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let g = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 5.0})));
    run(&mut s, "guide.move", json!({"id": g, "pin": {"x": 4.25}}));
    run(&mut s, "guide.move", json!({"id": g, "angle": 30.0}));
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 8], [7, 8]]})));
    (s, g, id)
}

fn let_go(s: &mut Session, id: u32, end: &str, to: (f64, f64)) -> Value {
    let page = first_page(s);
    run(s, "connector.reconnect", json!({"page": page, "id": id, "end": end, "target": {"x": to.0, "y": to.1}, "snap": true}))
}

/// The line of [`guide_and_line`] with its end let go at (5.5, 5.75), which the guide holds at (5.51226, 5.72877).
fn held() -> (Session, u32, u32) {
    let (mut s, g, id) = guide_and_line();
    let_go(&mut s, id, "end", (5.5, 5.75));
    assert_eq!(rows(&s, id), vec![("EndX".to_owned(), 12, g, "Connections.X1".to_owned(), 100)]);
    (s, g, id)
}

fn undo(s: &mut Session) {
    run(s, "edit.undo", json!({}));
}

#[test]
fn an_end_goes_to_the_foot_of_the_square_line_and_is_glued_to_a_point_that_comes_with_it() {
    let (mut s, g, id) = guide_and_line();
    let before = drawing(&s);
    let answer = let_go(&mut s, id, "end", (5.5, 5.75));
    assert!(near_p(end(&s, id), (5.51226, 5.72877), 1.0e-5), "{:?}: {answer}", end(&s, id));
    assert_eq!(answer["end"], json!({"guides": [g]}), "{answer}");
    let on = points(&s, g);
    assert_eq!(on.len(), 1, "{on:?}");
    let [x, y] = &on[0];
    assert!(x.0.is_none() && (x.1 - 1.45753).abs() < 1.0e-5, "a plain length along the guide from its pin: {x:?}");
    assert_eq!(y, &(Some("Height*0".to_owned()), 0.0));
    // The end follows a moved guide and a turned one, at the same distance from its pin.
    run(&mut s, "guide.move", json!({"id": g, "pin": {"y": 6.0}}));
    assert!(near_p(end(&s, id), (5.51226, 6.72877), 1.0e-5) && near_p(begin(&s, id), (2.0, 8.0), 1.0e-9), "{:?}", end(&s, id));
    undo(&mut s);
    run(&mut s, "guide.move", json!({"id": g, "angle": 45.0}));
    assert!(near_p(end(&s, id), (5.28063, 6.03063), 1.0e-5), "{:?}", end(&s, id));
    assert!((points(&s, g)[0][0].1 - 1.45753).abs() < 1.0e-5);
    undo(&mut s);
    undo(&mut s);
    assert_eq!(drawing(&s), before, "one Undo takes the glue and the point back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_point_goes_with_the_last_end_and_undo_brings_it_back() {
    let (mut s, g, id) = held();
    let_go(&mut s, id, "end", (7.0, 3.0));
    assert!(points(&s, g).is_empty() && rows(&s, id).is_empty(), "let go on empty paper: {:?}", points(&s, g));
    undo(&mut s);
    assert_eq!(points(&s, g).len(), 1);
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert!(points(&s, g).is_empty(), "the line is deleted: {:?}", points(&s, g));
    undo(&mut s);
    assert_eq!((points(&s, g).len(), rows(&s, id).len()), (1, 1));
    // The two ends of one line are two points, and each goes by itself.
    let_go(&mut s, id, "begin", (3.0, 4.3));
    assert_eq!((points(&s, g).len(), rows(&s, id).len()), (2, 2));
    let_go(&mut s, id, "begin", (2.0, 8.0));
    assert_eq!((points(&s, g).len(), rows(&s, id).len()), (1, 1));
    assert!(near_p(end(&s, id), (5.51226, 5.72877), 1.0e-5), "the other stays glued: {:?}", end(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_deleted_guide_leaves_the_end_where_it_is() {
    let (mut s, g, id) = held();
    let before = drawing(&s);
    run(&mut s, "guide.delete", json!({"id": g}));
    assert!(near_p(end(&s, id), (5.51226, 5.72877), 1.0e-5) && rows(&s, id).is_empty());
    assert_eq!(check_session(&s), Ok(()));
    undo(&mut s);
    assert_eq!(drawing(&s), before);
}

#[test]
fn a_line_drawn_onto_a_slanted_guide_is_glued_in_the_step_that_draws_it() {
    let (mut s, g, _) = guide_and_line();
    let before = drawing(&s);
    let answer = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 2], [5.5, 5.75]], "end": {"guides": [g]}}));
    let id = id_of(&answer);
    assert_eq!(answer["end"], json!({"guides": [g]}), "{answer}");
    assert!(near_p(end(&s, id), (5.51226, 5.72877), 1.0e-5), "{:?}", end(&s, id));
    assert_eq!((points(&s, g).len(), rows(&s, id).len()), (1, 1));
    undo(&mut s);
    assert_eq!(drawing(&s), before);
}

#[test]
fn a_level_guide_goes_before_a_slanted_one_and_a_connector_s_end_is_glued_as_a_line_s() {
    let (mut s, g, id) = guide_and_line();
    // Where a level guide crosses it, that one alone holds.
    let level = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 6.0})));
    let crossing = 4.25 + 1.0 / 30.0_f64.to_radians().tan();
    let_go(&mut s, id, "end", (crossing, 6.02));
    assert_eq!(rows(&s, id).iter().map(|row| (row.1, row.2)).collect::<Vec<_>>(), vec![(10, level), (11, level)]);
    assert!(points(&s, g).is_empty());
    // A connector's end is glued as a line's is, and the connector is routed again when the guide turns.
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 2.0, "y": 9.0}, "to": {"x": 5.5, "y": 5.75}, "snap": true})));
    assert!(near_p(end(&s, wire), (5.51226, 5.72877), 1.0e-5) && points(&s, g).len() == 1, "{:?}", end(&s, wire));
    run(&mut s, "guide.move", json!({"id": g, "angle": 45.0}));
    let route = crate::draw::shapes::edit::route(s.document().unwrap(), wire);
    assert!(near_p(end(&s, wire), (5.28063, 6.03063), 1.0e-5) && near_p(route[route.len() - 1], end(&s, wire), 1.0e-6), "{route:?}");
    run(&mut s, "shape.delete", json!({"ids": [wire]}));
    // With glue to guides off a line's end is not pulled either.
    run(&mut s, "snap.set", json!({"glue_guides": false}));
    let_go(&mut s, id, "end", (5.5, 5.75));
    assert!(near_p(end(&s, id), (5.5, 5.75), 1.0e-9) && rows(&s, id).is_empty(), "{:?}", end(&s, id));
}

#[test]
fn every_format_keeps_the_point_and_the_glue() {
    for extension in ["vsdx", "diacraft", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("glued.{extension}"));
        let (mut s, g, id) = held();
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert_eq!(rows(&t, id), vec![("EndX".to_owned(), 12, g, "Connections.X1".to_owned(), 100)], "{extension}");
        assert!(near_p(end(&t, id), (5.51226, 5.72877), 1.0e-3), "{extension}: {:?}", end(&t, id));
        let page = first_page(&t);
        run(&mut t, "guide.move", json!({"page": page, "id": g, "angle": 45.0}));
        assert!(near_p(end(&t, id), (5.28063, 6.03063), 1.0e-3), "{extension}: {:?}", end(&t, id));
        // The point is known as one that glue made: it goes with the end.
        let_go(&mut t, id, "end", (7.0, 3.0));
        assert!(points(&t, g).is_empty(), "{extension}: {:?}", points(&t, g));
        assert_eq!(check_session(&t), Ok(()), "{extension}");
    }
}

#[test]
fn a_file_s_guide_as_wide_as_the_page_takes_the_point_as_a_share_of_its_width() {
    let cells = r#"<Cell N="PinX" V="4.25"/><Cell N="PinY" V="5"/><Cell N="Width" V="8.5"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="4.25" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0.5235987755983"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="InfiniteLine" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0" F="Height*0.5"/><Cell N="A" V="8.5" F="Width*1"/><Cell N="B" V="0" F="Height*0.5"/></Row></Section>"#;
    let dir = Dir::new();
    let path = dir.path("file.vsdx");
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shape_with(7, r#" Type="Guide""#, cells))).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "snap.set", json!({"glue": true, "glue_guides": true, "grid": false, "ruler": false, "dynamic_grid": false}));
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 2], [5.5, 5.725]], "end": {"guides": [7]}})));
    assert!(near_p(end(&s, id), (5.50143, 5.72252), 1.0e-5), "{:?}", end(&s, id));
    let on = points(&s, 7);
    let [x, y] = &on[0];
    let share: f64 = x.0.as_deref().and_then(|f| f.strip_prefix("Width*")).unwrap().parse().unwrap();
    assert!((share - 0.670).abs() < 1.0e-3 && (x.1 - 8.5 * share).abs() < 1.0e-6, "{x:?}");
    assert_eq!(y.0.as_deref(), Some("Height*0"));
}
