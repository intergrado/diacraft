//! Edit Points on a member of a group (`docs/commands/draw.md` "Edit Points"): a member at any depth is listed and edited with its
//! points given on the page, the groups it is in turned or mirrored as they are; the groups round it are fitted again in the step of the edit, and a cell that ties the
//! member to its group's size keeps its tie.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::Pose;
use diacraft_engine::{EngineError, Session};
use diacraft_geom::{build_path, kurbo};
use diacraft_render::geom_rows;
use serde_json::{Value as Json, json};

use crate::draw::group::group_geometry::{four, group};
use crate::draw::group::group_size::{factor, number, own, resize_group};
use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The cells of an instance that follow its group, each with the cell of the group it follows.
const FOLLOWS: [(&str, &str); 4] = [("Width", "Width"), ("Height", "Height"), ("PinX", "Width"), ("PinY", "Height")];

// ---- what is there ------------------------------------------------------------------------------------------------------------------

fn found(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap()
}

fn cell_of(d: &Document, at: &ShapeRef, name: &str) -> f64 {
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

fn pose_of(d: &Document, at: &ShapeRef) -> Pose {
    let n = |name: &str| cell_of(d, at, name);
    Pose { pin: (n("PinX"), n("PinY")), loc: (n("LocPinX"), n("LocPinY")), angle: n("Angle"), flip_x: n("FlipX") != 0.0, flip_y: n("FlipY") != 0.0 }
}

/// The points of the first path of shape `id` on the page, worked out from the cells of the shape and of every group it is in, and not by the engine's listing.
fn page_path(d: &Document, id: u32) -> Vec<(f64, f64)> {
    let at = found(d, id);
    let res = Resolver::new(d);
    let rows = res.effective_rows(&SheetRef::Shape(at.clone()), &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    let (geom, _) = geom_rows(&rows);
    let size = kurbo::Size::new(cell_of(d, &at, "Width"), cell_of(d, &at, "Height"));
    let path = build_path(&geom, size).unwrap();
    let poses: Vec<Pose> = (1..=at.path.len()).rev().map(|len| pose_of(d, &ShapeRef { owner: at.owner, path: at.path[..len].to_vec() })).collect();
    let mut out = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), 0.001, |el| {
        if let kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) = el {
            out.push(poses.iter().fold((p.x, p.y), |p, pose| pose.up(p)));
        }
    });
    out
}

fn same_path(a: &[(f64, f64)], b: &[(f64, f64)], tolerance: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).abs() < tolerance && (a.1 - b.1).abs() < tolerance)
}

fn near_p(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

fn point_of(value: &Json) -> (f64, f64) {
    (value["x"].as_f64().unwrap(), value["y"].as_f64().unwrap())
}

fn vertices(s: &mut Session, id: u32) -> Json {
    run(s, "shape.vertices", json!({"id": id}))
}

fn row_of(listing: &Json, row: u64) -> &Json {
    listing["sections"][0]["rows"]
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["row"].as_u64() == Some(row)))
        .unwrap_or_else(|| panic!("no row {row}: {listing}"))
}

/// The vertex of row `row` on the page, as the engine lists it.
fn vertex(s: &mut Session, id: u32, row: u64) -> (f64, f64) {
    point_of(row_of(&vertices(s, id), row))
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The words a refused call is given, and nothing changed (document, history, revision).
fn refused(s: &mut Session, id: &str, params: Json) -> String {
    let before = snapshot(s);
    let error = s.execute(id, &params).expect_err(&format!("{id} {params} should be refused"));
    assert_eq!(snapshot(s), before, "{id} {params}: a refusal changes nothing");
    error.to_string()
}

// ---- the shapes ---------------------------------------------------------------------------------------------------------------------

/// A closed triangle (1,1), (3,1), (2,2) with its closing row.
fn triangle(s: &mut Session) -> u32 {
    let first = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [2, 2]], "continue": first}));
    run(s, "shape.close", json!({"id": first}));
    first
}

fn rectangle(s: &mut Session, from: [f64; 2], to: [f64; 2]) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [from, to]})))
}

/// The triangle and a rectangle (5,5)-(6,6), grouped: the group's box runs from (1,1) to (6,6). → (the session, the triangle, the rectangle, the group)
fn in_a_group() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let t = triangle(&mut s);
    let r = rectangle(&mut s, [5.0, 5.0], [6.0, 6.0]);
    let g = group(&mut s, &[t, r]);
    (s, t, r, g)
}

// ---- listing ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_of_a_group_is_listed_with_its_vertices_on_the_page() {
    let (mut s, t, _, g) = in_a_group();
    let listing = vertices(&mut s, t);
    assert_eq!(listing["editable"], json!(true), "{listing}");
    let got: Vec<(f64, f64)> = listing["sections"][0]["rows"].as_array().unwrap().iter().map(point_of).collect();
    for (got, want) in got.iter().zip([(1.0, 1.0), (3.0, 1.0), (2.0, 2.0), (1.0, 1.0)]) {
        assert!(near_p(*got, want), "{got:?} for {want:?}");
    }
    assert_eq!(got.len(), 4);
    // The group itself has no points of its own to edit.
    assert_eq!(vertices(&mut s, g)["editable"], json!(false));
}

// ---- each command -------------------------------------------------------------------------------------------------------------------

/// Runs `edit` on a fresh group, checks what it says of the triangle, and that the rectangle stayed, that it was one step and that one Undo gives the old drawing.
fn edited_member(edit: impl FnOnce(&mut Session, u32)) {
    let (mut s, t, r, _) = in_a_group();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let sibling = page_path(&before, r);
    edit(&mut s, t);
    let after = doc(&s);
    assert!(same_path(&page_path(after, r), &sibling, 1.0e-9), "the other member has not moved");
    assert_eq!(found(after, t).path.len(), 2, "still a member");
    assert!(undo_steps(&s) > steps);
    while undo_steps(&s) > steps {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(doc(&s), &before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_vertex_of_a_member_is_moved_to_where_it_is_asked_for_on_the_page() {
    edited_member(|s, t| {
        let steps = undo_steps(s);
        run(s, "shape.vertex_move", json!({"id": t, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
        assert_eq!(undo_steps(s), steps + 1, "one step");
        for (row, want) in [(1, (1.0, 1.0)), (2, (3.5, 0.5)), (3, (2.0, 2.0)), (4, (1.0, 1.0))] {
            let got = vertex(s, t, row);
            assert!(near_p(got, want), "row {row}: {got:?}");
        }
        assert!(page_path(doc(s), t).iter().any(|p| near_p(*p, (3.5, 0.5))), "and the drawing has it there");
    });
}

#[test]
fn a_segment_of_a_member_is_bent_through_the_place_on_the_page() {
    edited_member(|s, t| {
        run(s, "shape.segment_bend", json!({"id": t, "section": 0, "row": 2, "x": 2.0, "y": 0.75}));
        let listing = vertices(s, t);
        assert_eq!(row_of(&listing, 2)["kind"], json!("EllipticalArcTo"));
        assert!(near_p(point_of(&row_of(&listing, 2)["control"]), (2.0, 0.75)), "{listing}");
    });
}

#[test]
fn the_eccentricity_of_an_arc_of_a_member_takes_the_angle_on_the_page() {
    edited_member(|s, t| {
        run(s, "shape.segment_bend", json!({"id": t, "section": 0, "row": 2, "x": 2.0, "y": 0.75}));
        run(s, "shape.arc_eccentricity", json!({"id": t, "section": 0, "row": 2, "angle": 20, "ratio": 2}));
        let listing = vertices(s, t);
        let ellipse = &row_of(&listing, 2)["ellipse"];
        let angle = ellipse["angle"].as_f64().unwrap();
        assert!((angle - 20.0).abs() < 1.0e-6, "{angle}");
        assert!((ellipse["ratio"].as_f64().unwrap() - 2.0).abs() < 1.0e-6, "{ellipse}");
    });
}

#[test]
fn a_vertex_is_added_to_a_member_at_the_place_on_the_page() {
    edited_member(|s, t| {
        let answer = run(s, "shape.vertex_add", json!({"id": t, "section": 0, "x": 2.0, "y": 1.02}));
        assert_eq!(answer["rows"].as_u64(), Some(5));
        assert!(near_p(vertex(s, t, 2), (2.0, 1.0)));
    });
}

#[test]
fn a_vertex_of_a_member_is_deleted() {
    edited_member(|s, t| {
        let answer = run(s, "shape.vertex_delete", json!({"id": t, "section": 0, "row": 3}));
        assert_eq!(answer["rows"].as_u64(), Some(3));
        let listing = vertices(s, t);
        let got: Vec<(f64, f64)> = listing["sections"][0]["rows"].as_array().unwrap().iter().map(point_of).collect();
        for (got, want) in got.iter().zip([(1.0, 1.0), (3.0, 1.0), (1.0, 1.0)]) {
            assert!(near_p(*got, want), "{got:?} for {want:?}");
        }
    });
}

// ---- the group's box ----------------------------------------------------------------------------------------------------------------

#[test]
fn a_corner_drawn_out_past_the_box_of_its_group_grows_the_box_in_one_step_and_undo_gives_the_old_drawing() {
    let (mut s, t, r, g) = in_a_group();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let sibling = page_path(&before, r);
    run(&mut s, "shape.vertex_move", json!({"id": t, "section": 0, "row": 3, "x": 0.5, "y": 7.0}));
    assert_eq!(undo_steps(&s), steps + 1, "the group is fitted in the step of the edit");
    let d = doc(&s);
    for (name, want) in [("Width", 5.5), ("Height", 6.0), ("PinX", 3.25), ("PinY", 4.0)] {
        assert!((number(d, g, name) - want).abs() < 1.0e-9, "{name}: {}", number(d, g, name));
    }
    assert!(same_path(&page_path(d, r), &sibling, 1.0e-9), "the other member has not moved");
    assert!(near_p(vertex(&mut s, t, 3), (0.5, 7.0)));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- turned, mirrored and nested groups -------------------------------------------------------------------------------------------

/// Moves row 2 of the triangle to `to`: the point is where it was asked, the other vertices and the other shapes are where they were.
fn moved_on_the_page(s: &mut Session, t: u32, others: &[u32], to: (f64, f64)) {
    let rows: Vec<(f64, f64)> = [1, 2, 3].map(|row| vertex(s, t, row)).to_vec();
    let before: Vec<Vec<(f64, f64)>> = others.iter().map(|id| page_path(doc(s), *id)).collect();
    run(s, "shape.vertex_move", json!({"id": t, "section": 0, "row": 2, "x": to.0, "y": to.1}));
    let got = vertex(s, t, 2);
    assert!(near_p(got, to), "{got:?} for {to:?}");
    for (row, was) in [(1, rows[0]), (3, rows[2])] {
        let got = vertex(s, t, row);
        assert!(near_p(got, was), "row {row}: {got:?} for {was:?}");
    }
    assert!(page_path(doc(s), t).iter().any(|p| near_p(*p, to)), "and the drawing has it there");
    for (id, was) in others.iter().zip(&before) {
        assert!(same_path(&page_path(doc(s), *id), was, 1.0e-9), "shape {id} has not moved");
    }
    assert_eq!(check_session(s), Ok(()));
}

#[test]
fn a_member_of_a_turned_group_is_edited_where_the_pointer_gave_it() {
    let (mut s, t, r, g) = in_a_group();
    run(&mut s, "shape.rotate", json!({"ids": [g], "angle": 30}));
    moved_on_the_page(&mut s, t, &[r], (4.0, 0.5));
    assert!((number(doc(&s), g, "Angle") - 30.0_f64.to_radians()).abs() < 1.0e-9, "the group keeps its turn");
}

#[test]
fn a_member_of_a_mirrored_group_is_edited_where_the_pointer_gave_it() {
    for axis in ["horizontal", "vertical"] {
        let (mut s, t, r, g) = in_a_group();
        run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
        let at = vertex(&mut s, t, 2);
        moved_on_the_page(&mut s, t, &[r], (at.0 + 0.5, at.1 - 0.75));
    }
}

#[test]
fn a_member_of_a_group_in_a_group_is_edited_where_the_pointer_gave_it() {
    let (mut s, t, r, inner) = in_a_group();
    let beside = rectangle(&mut s, [8.0, 1.0], [9.0, 2.0]);
    let outer = group(&mut s, &[inner, beside]);
    run(&mut s, "shape.rotate", json!({"ids": [outer], "angle": 30}));
    run(&mut s, "shape.flip", json!({"ids": [outer], "axis": "horizontal"}));
    assert_eq!(found(doc(&s), t).path.len(), 3);
    let at = vertex(&mut s, t, 2);
    moved_on_the_page(&mut s, t, &[r, beside], (at.0 + 0.5, at.1 + 1.5));
    moved_on_the_page(&mut s, t, &[r, beside], (at.0 - 1.25, at.1 - 0.5));
}

// ---- refusals -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_locked_against_editing_its_vertices_says_so() {
    let (mut s, t, _, _) = in_a_group();
    run(&mut s, "shape.protect", json!({"ids": [t], "locks": {"LockVtxEdit": true}}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": t, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
    assert!(words.contains("LockVtxEdit"), "{words}");
    let listing = vertices(&mut s, t);
    assert_eq!(listing["editable"], json!(false));
    assert!(listing["sections"][0]["rows"].as_array().unwrap().iter().all(|r| r["editable"] == json!(false)), "{listing}");
}

#[test]
fn a_member_of_a_group_locked_against_changes_to_its_members_is_refused_in_the_words_of_the_lock() {
    let (mut s, t, _, g) = in_a_group();
    let beside = rectangle(&mut s, [8.0, 1.0], [9.0, 2.0]);
    let outer = group(&mut s, &[g, beside]);
    run(&mut s, "shape.protect", json!({"ids": [outer], "locks": {"LockGroup": true}}));
    for (id, params) in [
        ("shape.vertex_move", json!({"id": t, "section": 0, "row": 2, "x": 3.5, "y": 0.5})),
        ("shape.vertex_add", json!({"id": t, "section": 0, "x": 2.0, "y": 1.02})),
        ("shape.vertex_delete", json!({"id": t, "section": 0, "row": 3})),
        ("shape.segment_bend", json!({"id": t, "section": 0, "row": 2, "x": 2.0, "y": 0.75})),
    ] {
        let words = refused(&mut s, id, params);
        assert!(words.contains("which is locked against changes to its members"), "{id}: {words}");
        assert!(words.contains("Protection dialog"), "{id}: {words}");
    }
    assert_eq!(vertices(&mut s, t)["editable"], json!(false));
}

#[test]
fn a_member_on_a_locked_layer_is_refused() {
    let (mut s, t, _, _) = in_a_group();
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [t], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": t, "section": 0, "row": 2, "x": 3.5, "y": 0.5}));
    assert!(words.contains("locked layer"), "{words}");
}

#[test]
fn a_part_of_a_data_graphic_is_not_reshaped() {
    let mut s = blank_session();
    let host = rectangle(&mut s, [3.0, 3.0], [5.0, 4.0]);
    run(&mut s, "shapedata.define", json!({"id": host, "fields": [{"label": "Cost", "type": "number", "value": 5}]}));
    let items = json!([{"type": "data_bar", "field": "{Cost}"}]);
    run(&mut s, "data_graphic.define", json!({"name": "Costs", "items": items}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Costs", "ids": [host]}));
    let d = doc(&s);
    let part = d.shape(&found(d, host)).unwrap().children.iter().map(|c| c.id).next().expect("the graphic drew a part");
    let words = refused(&mut s, "shape.vertex_move", json!({"id": part, "section": 0, "row": 1, "x": 1.0, "y": 1.0}));
    assert!(words.contains("data graphic"), "{words}");
    let listing = vertices(&mut s, part);
    assert_eq!(listing["editable"], json!(false), "{listing}");
}

// ---- ties to the group's size -----------------------------------------------------------------------------------------------------

/// Whether `cell` of shape `id` is a tie to the group `group` that gives the number it holds.
fn is_tie(d: &Document, id: u32, cell: &str, of: &str, group: u32) -> bool {
    let held = own(d, id, cell).and_then(|c| c.formula.text().map(str::to_owned));
    held.and_then(|f| factor(&f, group, of)).is_some_and(|k| (k * number(d, group, of) - number(d, id, cell)).abs() < 1.0e-6)
}

/// The ids of the four instances' group, the drawing saved as a file and opened again: the ties are what the file holds.
fn a_files_group() -> (Session, u32) {
    let mut s = four();
    let g = group(&mut s, &[1, 2, 3]);
    let dir = Dir::new();
    let path = dir.path("tied.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut reopened = Session::new();
    run(&mut reopened, "file.open", json!({"path": path}));
    (reopened, g)
}

#[test]
fn a_member_tied_to_the_size_of_its_group_keeps_its_ties_and_the_group_can_be_resized() {
    let (mut s, g) = a_files_group();
    let before = doc(&s).clone();
    for (cell, of) in FOLLOWS {
        assert!(is_tie(&before, 1, cell, of, g), "the file holds the tie of {cell}");
    }
    let corner = vertex(&mut s, 1, 2);
    let to = (corner.0 + 0.5, corner.1 - 0.25);
    run(&mut s, "shape.vertex_move", json!({"id": 1, "section": 0, "row": 2, "x": to.0, "y": to.1}));
    let got = vertex(&mut s, 1, 2);
    assert!(near_p(got, to), "{got:?} for {to:?}");
    let d = doc(&s);
    assert!(number(d, 1, "Width") > number(&before, 1, "Width"), "the box followed the point");
    for (cell, of) in FOLLOWS {
        assert!(is_tie(d, 1, cell, of, g), "{cell} is still tied: {:?}", own(d, 1, cell).and_then(|c| c.formula.text().map(str::to_owned)));
    }
    let (width, was) = (number(d, g, "Width"), number(d, 1, "Width"));
    resize_group(&mut s, g, width * 2.0, number(&before, g, "Height"));
    assert!((number(doc(&s), 1, "Width") - was * 2.0).abs() < 1.0e-6, "the group's resize sizes the member");
    assert_eq!(check_session(&s), Ok(()));
}

fn write_formula(s: &mut Session, id: u32, addr: CellAddr, formula: &str, value: f64) {
    s.edit("write a formula", |d| {
        let failed = |e: String| EngineError::Failed { cmd: "test".into(), msg: e };
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).ok_or_else(|| failed("no shape".into()))?);
        let cell = Cell::with_formula(formula, Some(Value::from_text(&format!("{value}"))));
        d.write_cell(&sheet, &addr, CellEdit::Cell(cell), WriteOrigin::Drawing).map_err(|e| failed(e.to_string()))?;
        Ok(())
    })
    .unwrap();
}

fn x_of_row(d: &Document, id: u32, row: u32) -> (Option<String>, f64) {
    let addr = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), "X");
    let res = Resolver::new(d);
    let found_cell = res.resolve(&SheetRef::Shape(found(d, id)), &addr);
    let formula = found_cell.as_ref().and_then(|f| f.formula.cell).and_then(|c| c.formula.text().map(str::to_owned));
    let value = found_cell.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(f64::NAN);
    (formula, value)
}

#[test]
fn a_row_tied_to_the_size_of_its_group_keeps_its_tie_through_the_fit_of_the_group() {
    let (mut s, t, _, g) = in_a_group();
    let (_, x) = x_of_row(doc(&s), t, 2);
    let width = number(doc(&s), g, "Width");
    write_formula(&mut s, t, CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X"), &format!("Sheet.{g}!Width*{}", x / width), x);
    assert!(near_p(vertex(&mut s, t, 2), (3.0, 1.0)), "the tie gives the same vertex");
    run(&mut s, "shape.vertex_move", json!({"id": t, "section": 0, "row": 2, "x": 7.0, "y": 1.0}));
    assert!(near_p(vertex(&mut s, t, 2), (7.0, 1.0)));
    let d = doc(&s);
    let (formula, value) = x_of_row(d, t, 2);
    let k = formula.as_deref().and_then(|f| factor(f, g, "Width")).unwrap_or_else(|| panic!("the tie went: {formula:?}"));
    let width = number(d, g, "Width");
    assert!((k * width - value).abs() < 1.0e-6, "{k} of {width} is not {value}");
    let height = number(doc(&s), g, "Height");
    resize_group(&mut s, g, width * 2.0, height);
    let (_, after) = x_of_row(doc(&s), t, 2);
    assert!((after - value * 2.0).abs() < 1.0e-6, "the row follows the group: {after}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_edit_that_cannot_keep_a_tie_is_refused_and_nothing_changes() {
    let mut s = blank_session();
    let flat = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [2, 1]]})));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 1], [3, 1]], "continue": flat}));
    let g = group(&mut s, &[flat]);
    assert!(number(doc(&s), g, "Height").abs() < 1.0e-9, "a flat group");
    write_formula(&mut s, flat, CellAddr::direct("Height"), &format!("Sheet.{g}!Height*0.5"), 0.0);
    let words = refused(&mut s, "shape.vertex_move", json!({"id": flat, "section": 0, "row": 2, "x": 2.0, "y": 2.0}));
    assert!(words.contains("tie"), "{words}");
}
