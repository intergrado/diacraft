//! A group with no members of its own and none from its master, as Convert to Group makes of a plain shape: it counts as the shape it draws. Ungroup makes it
//! that shape again, and the operations, Edit Points and the connection points work on it as on any other shape.

use diacraft_doc::{Document, ShapeType};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::group::{assert_same_picture, at, end_on_page, render};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run, snapshot};

fn draw(s: &mut Session, tool: &str, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

/// A rectangle of its own, with text and a fill, from (1, 1) to (3, 2).
fn rectangle(s: &mut Session) -> u32 {
    let r = draw(s, "rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    run(s, "shape.set_text", json!({"id": r, "text": "plain"}));
    run(s, "shape.format", json!({"ids": [r], "fill": "#3366cc"}));
    r
}

fn convert(s: &mut Session, ids: &[u32]) {
    run(s, "shape.convert_to_group", json!({"ids": ids}));
}

fn ungroup(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.ungroup", json!({"ids": ids}))
}

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&at(d, id)).unwrap()
}

fn top(d: &Document) -> Vec<u32> {
    d.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn last_step(s: &Session) -> Option<&str> {
    s.history().and_then(|h| h.next_undo_label())
}

/// Ungroup of the converted shapes `ids` as one step that Undo takes back and Redo makes again, the drawing then being `plain`, what it was before the conversion.
fn assert_ungroups_to_the_plain_drawing(s: &mut Session, ids: &[u32], plain: &Document) {
    let converted = doc(s).clone();
    let picture = render(s);
    let steps = undo_steps(s);
    let answer = ungroup(s, ids);
    assert_eq!(answer, json!({"page": 1, "ungrouped": ids.len(), "ids": ids}));
    assert_eq!(doc(s), plain, "every cell, the text, the name and the place are as before both");
    assert_eq!(undo_steps(s), steps + 1, "one step");
    assert_eq!(last_step(s), Some("Ungroup"));
    assert_same_picture(s, &picture, "a plain shape draws what the empty group drew");
    assert_eq!(check_session(s), Ok(()));
    run(s, "edit.undo", json!({}));
    assert_eq!(doc(s), &converted, "Undo gives the empty group back");
    run(s, "edit.redo", json!({}));
    assert_eq!(doc(s), plain, "Redo makes the plain shape again");
}

#[test]
fn ungroup_of_a_converted_rectangle_gives_the_plain_shape_back_with_every_cell_as_before() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    let plain = doc(&s).clone();
    convert(&mut s, &[r]);
    assert_ungroups_to_the_plain_drawing(&mut s, &[r], &plain);
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Shape);
}

#[test]
fn ungroup_of_a_converted_line_gives_the_line_back_with_its_two_ends() {
    let mut s = blank_session();
    let line = draw(&mut s, "line", json!([[1.0, 1.0], [4.0, 3.0]]));
    let plain = doc(&s).clone();
    let (begin, end) = (end_on_page(&plain, line, "Begin"), end_on_page(&plain, line, "End"));
    convert(&mut s, &[line]);
    assert_ungroups_to_the_plain_drawing(&mut s, &[line], &plain);
    assert_eq!((end_on_page(doc(&s), line, "Begin"), end_on_page(doc(&s), line, "End")), (begin, end));
}

#[test]
fn a_connector_glued_to_a_converted_shape_at_both_ends_stays_glued_through_ungroup() {
    let mut s = blank_session();
    let a = rectangle(&mut s);
    let b = draw(&mut s, "rectangle", json!([[6.0, 4.0], [7.0, 5.0]]));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let glued = doc(&s).pages.get(0).unwrap().connects.clone();
    assert_eq!(glued.len(), 2, "both ends are glued");
    let plain = doc(&s).clone();
    convert(&mut s, &[a, b]);
    assert_ungroups_to_the_plain_drawing(&mut s, &[a, b], &plain);
    assert_eq!(doc(&s).pages.get(0).unwrap().connects, glued);
    assert!(doc(&s).pages.get(0).unwrap().connects.iter().all(|row| row.from_sheet == c));
}

#[test]
fn two_converted_shapes_and_a_group_are_each_ungrouped_as_their_kind_asks_in_one_step() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    let e = draw(&mut s, "ellipse", json!([[4.0, 4.0], [5.0, 5.0]]));
    let a = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    convert(&mut s, &[r, e]);
    let picture = render(&s);
    let steps = undo_steps(&s);
    let answer = ungroup(&mut s, &[r, e, g]);
    assert_eq!(answer["ungrouped"], 3, "{answer}");
    let mut ids: Vec<u64> = answer["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    ids.sort_unstable();
    assert_eq!(ids, [r, e, a, b].map(u64::from), "{answer}");
    assert_eq!((&shape_of(doc(&s), r).kind, &shape_of(doc(&s), e).kind), (&ShapeType::Shape, &ShapeType::Shape));
    assert_eq!(top(doc(&s)), [r, e, a, b]);
    assert_eq!(undo_steps(&s), steps + 1, "one step for all of them");
    assert_eq!(last_step(&s), Some("Ungroup"));
    assert_same_picture(&s, &picture, "nothing moved");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_converted_shape_that_is_a_member_of_a_group_is_ungrouped_inside_it() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    let e = draw(&mut s, "ellipse", json!([[4.0, 4.0], [5.0, 5.0]]));
    convert(&mut s, &[r]);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [r, e]})));
    let picture = render(&s);
    assert_eq!(ungroup(&mut s, &[r]), json!({"page": 1, "ungrouped": 1, "ids": [r]}));
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Shape);
    assert_eq!(shape_of(doc(&s), g).children.len(), 2, "it is a member still");
    assert_same_picture(&s, &picture, "nothing moved");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_converted_shape_with_a_data_graphic_is_left_until_the_graphic_is_taken_off() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    convert(&mut s, &[r]);
    run(&mut s, "shapedata.define", json!({"id": r, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "50"}]}));
    let bar = json!({"type": "data_bar", "style": "Estuary Gauge", "field": "{Progress}"});
    run(&mut s, "data_graphic.define", json!({"name": "Gauge", "items": [bar]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge", "ids": [r]}));
    assert_eq!(ungroup(&mut s, &[r]), json!({"page": 1, "ungrouped": 0, "ids": []}), "The graphic's members are not taken apart");
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Group);
    assert_eq!(shape_of(doc(&s), r).children.len(), 1);
    run(&mut s, "data_graphic.remove", json!({"ids": [r]}));
    assert_eq!(ungroup(&mut s, &[r]), json!({"page": 1, "ungrouped": 1, "ids": [r]}));
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Shape);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ungroup_of_a_converted_shape_is_refused_by_lock_group_and_by_a_locked_layer_as_of_any_group() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    convert(&mut s, &[r]);
    run(&mut s, "sheet.set_cell", json!({"id": r, "page": 1, "cell": "LockGroup", "formula": "1"}));
    let before = snapshot(&s);
    let locked = s.execute("shape.ungroup", &json!({"ids": [r]})).unwrap_err().to_string();
    assert!(locked.contains("so it was not ungrouped"), "{locked}");
    assert_eq!(snapshot(&s), before);
    run(&mut s, "sheet.set_cell", json!({"id": r, "page": 1, "cell": "LockGroup", "formula": "0"}));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [r], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let locked = s.execute("shape.ungroup", &json!({"ids": [r]})).unwrap_err().to_string();
    assert!(locked.contains("which is locked"), "{locked}");
    assert_eq!(snapshot(&s), before);
}

/// Saved and opened again, the empty group is ungrouped as before, and saving into the same file keeps it a plain shape.
#[test]
fn a_converted_shape_saved_as_diacraft_or_vsdx_is_ungrouped_after_it_is_opened_and_stays_plain_when_saved_again() {
    for name in ["converted.diacraft", "converted.vsdx"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let r = rectangle(&mut s);
        convert(&mut s, &[r]);
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut held = Session::isolated();
        run(&mut held, "file.open", json!({"path": dir.path(name)}));
        let r = plain_of(&held);
        assert_eq!(shape_of(doc(&held), r).kind, ShapeType::Group, "{name}");
        assert_eq!(ungroup(&mut held, &[r])["ungrouped"], 1, "{name}");
        run(&mut held, "file.save", json!({}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        let r = plain_of(&again);
        let shape = shape_of(doc(&again), r);
        assert_eq!(shape.kind, ShapeType::Shape, "{name}");
        assert!(shape.sheet.sections.iter().any(|section| section.name.as_str() == "Geometry"), "{name}: its outline is its own");
    }
}

/// The `ID` of the shape of the first page that holds the text "plain".
fn plain_of(s: &Session) -> u32 {
    let holds = |shape: &diacraft_doc::Shape| {
        shape.text.as_ref().is_some_and(|t| t.parts.iter().any(|p| matches!(p, diacraft_doc::TextPart::Chars(c) if c.contains("plain"))))
    };
    doc(s).pages.get(0).unwrap().shapes.iter().find(|shape| holds(shape)).map(|shape| shape.id).expect("a shape holds the text")
}

#[test]
fn an_operation_works_on_a_converted_rectangle_and_gives_a_plain_shape() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    let other = draw(&mut s, "rectangle", json!([[2.0, 1.5], [4.0, 2.5]]));
    convert(&mut s, &[r]);
    let answer = run(&mut s, "shape.union", json!({"ids": [r, other]}));
    let made = top(doc(&s));
    assert_eq!(made.len(), 1, "{answer}");
    let shape = shape_of(doc(&s), made[0]);
    assert_eq!(shape.kind, ShapeType::Shape, "the result is a plain shape");
    assert!(shape.children.is_empty());
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn edit_points_add_a_vertex_to_a_converted_rectangle() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    convert(&mut s, &[r]);
    let listed = run(&mut s, "shape.vertices", json!({"id": r}));
    assert_eq!(listed["editable"], true, "{listed}");
    let rows = |listed: &Json| listed["sections"][0]["rows"].as_array().unwrap().len();
    let before = rows(&listed);
    run(&mut s, "shape.vertex_add", json!({"id": r, "x": 2.0, "y": 1.0}));
    assert_eq!(rows(&run(&mut s, "shape.vertices", json!({"id": r}))), before + 1);
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Group, "the edit changes the outline, not the type");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn edit_points_move_the_end_of_a_converted_line_as_of_the_drawn_line_it_is() {
    let mut s = blank_session();
    let line = draw(&mut s, "line", json!([[1.0, 1.0], [4.0, 3.0]]));
    convert(&mut s, &[line]);
    let listed = run(&mut s, "shape.vertices", json!({"id": line}));
    assert_eq!(listed["editable"], true, "{listed}");
    let last = listed["sections"][0]["rows"].as_array().unwrap().last().unwrap()["row"].as_u64().unwrap();
    run(&mut s, "shape.vertex_move", json!({"id": line, "section": 0, "row": last, "x": 5.0, "y": 2.0}));
    let (begin, end) = (end_on_page(doc(&s), line, "Begin"), end_on_page(doc(&s), line, "End"));
    assert!((begin.0 - 1.0).abs() < 1.0e-6 && (begin.1 - 1.0).abs() < 1.0e-6, "{begin:?}");
    assert!((end.0 - 5.0).abs() < 1.0e-6 && (end.1 - 2.0).abs() < 1.0e-6, "the line's end goes with its vertex: {end:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn connection_points_are_shown_and_added_on_a_converted_rectangle() {
    let mut s = blank_session();
    let r = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.convert_to_group", json!({"ids": [r], "break_master": true}));
    let edges = run(&mut s, "shape.connection_edges", json!({"id": r}));
    assert!(edges["shapes"][0]["refused"].is_null(), "{edges}");
    let answer = run(&mut s, "shape.connection_points", json!({"id": r, "action": "double"}));
    assert_eq!(answer["changed"], true, "{answer}");
    let shape = &answer["shapes"][0];
    assert!(shape["points_after"].as_u64() > shape["points_before"].as_u64(), "{answer}");
    assert_eq!(check_session(&s), Ok(()));
}
