//! A group with no members of its own and none from its master, as Convert to Group makes of a plain shape: it counts as the shape it draws. Ungroup makes it
//! that shape again, and the operations, Edit Points and the connection points work on it as on any other shape.

use diacraft_doc::{Document, Owner, ShapeType};
use diacraft_engine::Session;
use diacraft_engine::draw::MAX_GROUP_DEPTH;
use serde_json::{Value as Json, json};

use super::group::{assert_same_picture, at, drawing_with_a_master_group_of_groups, end_on_page, render};
use crate::draw::group::metafile_convert::{insert_at, near, number};
use crate::draw::pictures::pictures::real_png;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::support::native_common::Dir;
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

/// A group whose only member is deleted: no words and no outline of its own.
fn emptied_group(s: &mut Session) -> u32 {
    let member = draw(s, "rectangle", json!([[1.0, 1.0], [2.0, 2.0]]));
    let g = id_of(&run(s, "shape.group", json!({"ids": [member]})));
    run(s, "shape.delete", json!({"ids": [member]}));
    assert!(shape_of(doc(s), g).children.is_empty());
    g
}

#[test]
fn ungroup_of_an_empty_group_with_no_words_or_outline_deletes_it() {
    let mut s = blank_session();
    let g = emptied_group(&mut s);
    assert_eq!(top(doc(&s)), [g]);
    let answer = ungroup(&mut s, &[g]);
    assert_eq!(top(doc(&s)).len(), 0, "the unseen shape is gone: {answer}");
    assert!(doc(&s).find_shape(Owner::Page(1), g).is_none());
    assert_eq!(last_step(&s), Some("Ungroup"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(top(doc(&s)), [g], "one Undo brings the group back");
    assert_eq!(shape_of(doc(&s), g).kind, ShapeType::Group);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ungroup_of_an_empty_group_with_words_becomes_a_plain_shape() {
    let mut s = blank_session();
    let g = emptied_group(&mut s);
    run(&mut s, "shape.set_text", json!({"id": g, "text": "words"}));
    let answer = ungroup(&mut s, &[g]);
    assert_eq!(top(doc(&s)), [g]);
    assert_eq!(shape_of(doc(&s), g).kind, ShapeType::Shape);
    assert!(shape_of(doc(&s), g).children.is_empty());
    assert_eq!(answer, json!({"page": 1, "ungrouped": 1, "ids": [g]}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ungroup_of_an_empty_group_with_an_outline_becomes_a_plain_shape() {
    let mut s = blank_session();
    let r = draw(&mut s, "rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    run(&mut s, "shape.format", json!({"ids": [r], "fill": "#3366cc"}));
    convert(&mut s, &[r]);
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Group);
    let answer = ungroup(&mut s, &[r]);
    assert_eq!(top(doc(&s)), [r]);
    assert_eq!(shape_of(doc(&s), r).kind, ShapeType::Shape);
    assert_eq!(answer, json!({"page": 1, "ungrouped": 1, "ids": [r]}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ungroup_of_an_empty_group_on_a_locked_layer_or_locked_against_deletion_stays_as_today() {
    let mut s = blank_session();
    let locked = emptied_group(&mut s);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [locked], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let refused = s.execute("shape.ungroup", &json!({"ids": [locked]})).unwrap_err().to_string();
    assert!(refused.contains("which is locked"), "{refused}");
    assert_eq!(top(doc(&s)).len(), 1, "a group on a locked layer stays");
    assert_eq!(snapshot(&s), before);

    let mut s = blank_session();
    let locked = emptied_group(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": locked, "page": 1, "cell": "LockDelete", "formula": "1"}));
    let answer = ungroup(&mut s, &[locked]);
    assert_eq!(top(doc(&s)).len(), 1, "a group locked against deletion stays: {answer}");
    assert_eq!(shape_of(doc(&s), locked).kind, ShapeType::Shape, "it becomes a plain shape as today");
    assert_eq!(check_session(&s), Ok(()));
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

// ---- a glued connector ------------------------------------------------------------------------------------------------------------------------------------

/// The drawing: two rectangles 1 wide and 1 high with their middles at (2, 6) and (6, 6), and a connector glued to the whole of each: the Dynamic connector of the stencil with `master`, else the
/// Connector tool's. → the rectangles `a` and `b` and the connector.
fn joined(master: bool) -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = draw(&mut s, "rectangle", json!([[1.5, 5.5], [2.5, 6.5]]));
    let b = draw(&mut s, "rectangle", json!([[5.5, 5.5], [6.5, 6.5]]));
    let mut add = json!({"page": 1, "from": {"id": a}, "to": {"id": b}});
    if master {
        add["stencil"] = json!("connectors");
        add["master"] = json!("connectors.dynamic-connector");
    }
    let c = id_of(&run(&mut s, "connector.add", add));
    (s, a, b, c)
}

/// The formulas of the four end cells.
fn end_formulas(s: &Session, id: u32) -> Vec<Option<String>> {
    let shape = shape_of(doc(s), id);
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| shape.sheet.cell(name).and_then(|cell| cell.formula.text().map(str::to_owned))).to_vec()
}

fn connects(s: &Session) -> diacraft_doc::Connects {
    doc(s).pages.get(0).unwrap().connects.clone()
}

/// Moves shape `a` 1 inch up and holds the connector `c` to the route V86 reads, still glued at both ends.
#[track_caller]
fn assert_routed_again(s: &mut Session, a: u32, c: u32) {
    run(s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 1.0}));
    let got = route(doc(s), c);
    let want = [(2.5, 7.0), (6.0, 7.0), (6.0, 6.5)];
    let near = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-6 && (g.1 - w.1).abs() < 1.0e-6);
    assert!(near, "the connector is routed again: {got:?}");
    assert_eq!(connects(s).len(), 2, "both ends are still glued");
}

/// V86, a connector glued at its begin alone: nothing is asked and nothing seen changes. The begin goes on following its shape and the free end stays where it is.
#[test]
fn a_connector_with_a_free_end_is_converted_and_follows_its_glued_end_alone() {
    let mut s = blank_session();
    let a = draw(&mut s, "rectangle", json!([[1.5, 5.5], [2.5, 6.5]]));
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"x": 5.0, "y": 3.0}})));
    let (picture, name) = (render(&s), shape_of(doc(&s), c).name.clone());
    let (formulas, glued, begin) = (end_formulas(&s, c), connects(&s), end_on_page(doc(&s), c, "Begin"));
    convert(&mut s, &[c]);
    assert_eq!((shape_of(doc(&s), c).kind.clone(), shape_of(doc(&s), c).name.clone()), (ShapeType::Group, name));
    assert_eq!((end_formulas(&s, c), connects(&s)), (formulas, glued));
    assert_same_picture(&s, &picture, "nothing to be seen");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 1.0}));
    assert_ne!(end_on_page(doc(&s), c, "Begin"), begin, "the glued end follows");
    let end = end_on_page(doc(&s), c, "End");
    near("the free end across", end.0, 5.0);
    near("the free end up", end.1, 3.0);
    assert_eq!(connects(&s).len(), 1, "one end is glued still");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_glued_connector_becomes_a_group_with_no_members_and_is_still_routed() {
    let (mut s, a, _, c) = joined(false);
    let (formulas, glued, was) = (end_formulas(&s, c), connects(&s), route(doc(&s), c));
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.convert_to_group", json!({"ids": [c]}));
    assert_eq!(
        answer,
        json!({"page": 1, "converted": [{"picture": c, "group": c, "shapes": 0}], "skipped": [], "notes": []}),
        "a connector with no master asks nothing"
    );
    let shape = shape_of(doc(&s), c);
    assert_eq!((shape.kind.clone(), shape.children.len()), (ShapeType::Group, 0));
    assert_eq!((end_formulas(&s, c), connects(&s), route(doc(&s), c)), (formulas, glued, was), "glued and routed as before");
    assert_eq!((undo_steps(&s), last_step(&s)), (steps + 1, Some("Convert to Group")));
    assert_eq!(check_session(&s), Ok(()));
    assert_routed_again(&mut s, a, c);
    assert_eq!(shape_of(doc(&s), c).kind, ShapeType::Group);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_of_a_master_is_converted_only_with_break_master_and_is_still_routed() {
    let (mut s, a, _, c) = joined(true);
    assert!(shape_of(doc(&s), c).master.is_some());
    let before = snapshot(&s);
    let words = s.execute("shape.convert_to_group", &json!({"ids": [c]})).unwrap_err().to_string();
    assert!(words.contains("was made from a master"), "{words}");
    assert_eq!(snapshot(&s), before, "nothing changed");
    let (formulas, glued, steps) = (end_formulas(&s, c), connects(&s), undo_steps(&s));
    run(&mut s, "shape.convert_to_group", json!({"ids": [c], "break_master": true}));
    let shape = shape_of(doc(&s), c);
    assert_eq!((shape.kind.clone(), shape.children.len(), shape.master), (ShapeType::Group, 0, None));
    assert_eq!((end_formulas(&s, c), connects(&s)), (formulas, glued), "the ends and their glue are as before");
    assert_eq!((undo_steps(&s), last_step(&s)), (steps + 1, Some("Convert to Group")));
    assert_eq!(check_session(&s), Ok(()));
    assert_routed_again(&mut s, a, c);
}

#[test]
fn ungroup_of_a_converted_connector_gives_it_back_as_a_connector_glued_as_it_was() {
    let (mut s, a, _, c) = joined(false);
    let plain = doc(&s).clone();
    run(&mut s, "shape.convert_to_group", json!({"ids": [c]}));
    assert_ungroups_to_the_plain_drawing(&mut s, &[c], &plain);
    assert_eq!(shape_of(doc(&s), c).kind, ShapeType::Shape);
    run(&mut s, "connector.reset", json!({"page": 1, "ids": [c]}));
    assert_routed_again(&mut s, a, c);
}

#[test]
fn a_converted_connector_is_reset_and_reversed_as_a_connector() {
    let (mut s, a, b, c) = joined(false);
    run(&mut s, "shape.convert_to_group", json!({"ids": [c]}));
    run(&mut s, "connector.reset", json!({"page": 1, "ids": [c]}));
    run(&mut s, "connector.reverse_ends", json!({"page": 1, "id": c}));
    let rows = connects(&s);
    assert_eq!(rows.iter().find(|row| row.from_cell.as_deref() == Some("BeginX")).map(|row| row.to_sheet), Some(b));
    assert_eq!(rows.iter().find(|row| row.from_cell.as_deref() == Some("EndX")).map(|row| row.to_sheet), Some(a));
    assert_eq!(shape_of(doc(&s), c).kind, ShapeType::Group);
    assert_eq!(check_session(&s), Ok(()));
}

/// A connector whose line shows nothing is no shape with no outline: Ungroup keeps it.
#[test]
fn a_converted_connector_that_shows_no_line_is_not_taken_away_by_ungroup() {
    let (mut s, _, _, c) = joined(false);
    run(&mut s, "sheet.set_cell", json!({"id": c, "page": 1, "cell": "LinePattern", "formula": "0"}));
    run(&mut s, "shape.convert_to_group", json!({"ids": [c]}));
    ungroup(&mut s, &[c]);
    assert_eq!(shape_of(doc(&s), c).kind, ShapeType::Shape);
    assert_eq!(connects(&s).len(), 2);
}

#[test]
fn a_converted_connector_saved_as_diacraft_or_vsdx_is_routed_after_it_is_opened() {
    for name in ["connector.diacraft", "connector.vsdx"] {
        let dir = Dir::new();
        let (mut s, a, _, c) = joined(false);
        run(&mut s, "shape.convert_to_group", json!({"ids": [c]}));
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut held = Session::isolated();
        run(&mut held, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(shape_of(doc(&held), c).kind, ShapeType::Group, "{name}");
        assert_eq!(connects(&held).len(), 2, "{name}: both ends glued");
        assert_routed_again(&mut held, a, c);
        assert_eq!(check_session(&held), Ok(()), "{name}");
    }
}

/// An `.odg` and a `.drawio` hold no group without members: the connector comes back as a connector that is a plain shape, glued and routed, and the `.odg` save says so.
#[test]
fn a_converted_connector_saved_as_odg_or_drawio_comes_back_as_a_plain_connector() {
    for name in ["connector.odg", "connector.drawio"] {
        let dir = Dir::new();
        let (mut s, _, _, c) = joined(false);
        run(&mut s, "shape.convert_to_group", json!({"ids": [c]}));
        let saved = run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        if name.ends_with(".odg") {
            assert!(saved.to_string().contains("group with no members"), "{saved}");
        }
        let mut held = Session::isolated();
        run(&mut held, "file.open", json!({"path": dir.path(name)}));
        // A reader may number its pages from 0, so the shapes are found on the page that is there.
        let line = |s: &Session| {
            let page = doc(s).pages.get(0).unwrap();
            let line = page.shapes.iter().find(|shape| shape.sheet.cell("BeginX").is_some()).unwrap_or_else(|| panic!("{name}: no connector"));
            (line.kind.clone(), number(line, "BeginY"), page.connects.clone())
        };
        let (kind, was, connects) = line(&held);
        assert_eq!(kind, ShapeType::Shape, "{name}");
        assert_eq!(connects.len(), 2, "{name}: both ends glued");
        assert_eq!(check_session(&held), Ok(()), "{name}");
        let held_a = connects.iter().find(|row| row.from_cell.as_deref() == Some("BeginX")).unwrap().to_sheet;
        run(&mut held, "shape.move", json!({"ids": [held_a], "dx": 0.0, "dy": 1.0}));
        assert!(line(&held).1 > was + 0.4, "{name}: the end follows its shape");
    }
}

// ---- a member of a group -----------------------------------------------------------------------------------------------------------------------------------

/// The drawing: three rectangles grouped. → the three members and the group.
fn grouped_three() -> (Session, [u32; 3], u32) {
    let mut s = blank_session();
    let members = [1.0, 4.0, 7.0].map(|x| draw(&mut s, "rectangle", json!([[x, 1.0], [x + 2.0, 2.0]])));
    run(&mut s, "shape.set_text", json!({"id": members[1], "text": "middle"}));
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": members})));
    (s, members, g)
}

fn member_ids(d: &Document, group: u32) -> Vec<u32> {
    shape_of(d, group).children.iter().map(|shape| shape.id).collect()
}

/// The words `shape.convert_to_group` of `ids` is refused in, with nothing changed.
fn not_converted(s: &mut Session, ids: &[u32]) -> String {
    let before = snapshot(s);
    let words = s.execute("shape.convert_to_group", &json!({"ids": ids})).expect_err("the call is refused").to_string();
    assert_eq!(snapshot(s), before, "{words}: nothing changed");
    words
}

#[test]
fn v93_a_member_of_a_group_is_converted_in_place_and_keeps_its_ties_to_the_group() {
    let (mut s, [a, b, c], g) = grouped_three();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.convert_to_group", json!({"ids": [b]}));
    assert_eq!(answer["converted"], json!([{"picture": b, "group": b, "shapes": 0}]), "no break_master is needed: {answer}");
    assert_eq!(member_ids(doc(&s), g), [a, b, c], "at its place in the group");
    let (member, was) = (shape_of(doc(&s), b), shape_of(&before, b));
    assert_eq!((member.kind.clone(), member.children.len()), (ShapeType::Group, 0));
    assert_eq!((&member.sheet, &member.text), (&was.sheet, &was.text), "its cells, ties and words as before");
    assert_eq!(shape_of(doc(&s), g).sheet, shape_of(&before, g).sheet, "the group keeps its place and size");
    assert_eq!((undo_steps(&s), last_step(&s)), (steps + 1, Some("Convert to Group")));
    assert_eq!(check_session(&s), Ok(()));

    let (width, height) = (number(shape_of(doc(&s), g), "Width"), number(shape_of(doc(&s), g), "Height"));
    let (x, y) = (number(shape_of(doc(&s), g), "PinX"), number(shape_of(doc(&s), g), "PinY"));
    let narrow = number(shape_of(doc(&s), b), "Width");
    run(&mut s, "shape.resize", json!({"id": g, "x": x, "y": y, "width": width * 2.0, "height": height}));
    near("the member grows with the group", number(shape_of(doc(&s), b), "Width"), narrow * 2.0);

    assert_eq!(ungroup(&mut s, &[b]), json!({"page": 1, "ungrouped": 1, "ids": [b]}));
    assert_eq!(shape_of(doc(&s), b).kind, ShapeType::Shape);
    assert_eq!(member_ids(doc(&s), g), [a, b, c], "still a member");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v93_a_member_and_a_shape_of_the_page_are_converted_in_one_step() {
    let (mut s, [_, b, _], g) = grouped_three();
    let r = draw(&mut s, "rectangle", json!([[1.0, 5.0], [2.0, 6.0]]));
    let steps = undo_steps(&s);
    run(&mut s, "shape.convert_to_group", json!({"ids": [b, r]}));
    assert_eq!((shape_of(doc(&s), b).kind.clone(), shape_of(doc(&s), r).kind.clone()), (ShapeType::Group, ShapeType::Group));
    assert_eq!(shape_of(doc(&s), g).children.len(), 3);
    assert_eq!(undo_steps(&s), steps + 1, "one step");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v93_lock_group_and_a_locked_layer_refuse_a_member() {
    let (mut s, [_, b, _], g) = grouped_three();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": g, "cell": "LockGroup", "formula": "1"}));
    let words = not_converted(&mut s, &[b]);
    assert!(words.contains("locked against changes to its members"), "{words}");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": g, "cell": "LockGroup", "formula": "0"}));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = not_converted(&mut s, &[b]);
    assert!(words.contains("Frozen"), "{words}");
}

#[test]
fn v93_a_bitmap_in_a_group_is_refused() {
    let dir = Dir::new();
    let mut s = blank_session();
    let png = insert_at(&mut s, &dir, "picture.png", &real_png(4, 2), (4.0, 5.0));
    let r = draw(&mut s, "rectangle", json!([[1.0, 1.0], [2.0, 2.0]]));
    run(&mut s, "shape.group", json!({"ids": [png, r]}));
    let words = not_converted(&mut s, &[png]);
    assert!(words.contains("is a PNG"), "{words}");
}

#[test]
fn a_member_that_comes_from_a_master_of_its_own_is_converted_only_with_break_master() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let words = not_converted(&mut s, &[a]);
    assert!(words.contains("was made from a master"), "{words}");
    run(&mut s, "shape.convert_to_group", json!({"ids": [a], "break_master": true}));
    let member = shape_of(doc(&s), a);
    assert_eq!((member.kind.clone(), member.children.len(), member.master), (ShapeType::Group, 0, None));
    assert!(shape_of(doc(&s), b).master.is_some(), "the other member keeps its master");
    assert_eq!(member_ids(doc(&s), g), [a, b]);
    assert_eq!(check_session(&s), Ok(()));
}

/// A part of a grouped shape of a stencil is converted where it stands and keeps its link, and the whole shape keeps its master. The other parts that are refused are those of a
/// data graphic, of a container of a design and of a table.
#[test]
fn a_part_of_a_grouped_shape_of_a_stencil_is_converted_where_it_stands() {
    let dir = Dir::new();
    let path = dir.path("master.vsdx");
    std::fs::write(&path, drawing_with_a_master_group_of_groups()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let answer = run(&mut s, "shape.convert_to_group", json!({"ids": [12]}));
    assert_eq!(answer["converted"], json!([{"picture": 12, "group": 12, "shapes": 0}]), "no break_master is needed: {answer}");
    let part = shape_of(doc(&s), 12);
    assert_eq!((part.kind.clone(), part.master_shape), (ShapeType::Group, Some(6)));
    assert_eq!(member_ids(doc(&s), 11), [12]);
    assert!(shape_of(doc(&s), 10).master.is_some(), "the whole shape keeps its master");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_part_of_a_data_graphic_is_refused() {
    let mut s = blank_session();
    let r = rectangle(&mut s);
    run(&mut s, "shapedata.define", json!({"id": r, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "50"}]}));
    let bar = json!({"type": "data_bar", "style": "Estuary Gauge", "field": "{Progress}"});
    run(&mut s, "data_graphic.define", json!({"name": "Gauge", "items": [bar]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge", "ids": [r]}));
    // The graphic is a group on the shape, and its shapes are below it.
    let mut item = shape_of(doc(&s), r).children.get(0).unwrap();
    while let Some(inner) = item.children.get(0) {
        item = inner;
    }
    let item = item.id;
    let words = not_converted(&mut s, &[item]);
    assert!(words.contains("is part of a data graphic"), "{words}");
}

#[test]
fn a_part_of_a_container_of_a_design_is_refused() {
    let mut s = blank_session();
    let c = id_of(&run(&mut s, "container.add", json!({"style": "elm-ledger", "heading": "Title", "x": 4.25, "y": 5.5})));
    let part = member_ids(doc(&s), c)[0];
    let words = not_converted(&mut s, &[part]);
    assert!(words.contains("is part of a container of a design"), "{words}");
}

#[test]
fn a_cell_of_a_table_is_refused_as_a_part_of_it() {
    let dir = crate::support::odg_build::Dir::new();
    let (mut s, table) = crate::io::formats::odgfile::odg_tables::opened(&dir);
    let page = doc(&s).pages.get(0).unwrap().id;
    let cell = diacraft_engine::draw::table_cells(doc(&s), page, table)[0];
    let words = not_converted(&mut s, &[cell]);
    assert!(words.contains("is part of a table"), "{words}");
}

/// A group of a drawing nested as deep as a file may hold: a member at that depth would be a group past the limit.
#[test]
fn a_member_nested_past_the_limit_is_refused() {
    use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
    let cells = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#;
    let deepest = u32::try_from(MAX_GROUP_DEPTH).unwrap() + 1;
    let mut nested = shape_with(deepest, r#" Type="Shape""#, cells);
    for id in (1..deepest).rev() {
        nested = shape_with(id, r#" Type="Group""#, &format!("{cells}<Shapes>{nested}</Shapes>"));
    }
    let dir = Dir::new();
    let path = dir.path("deep.vsdx");
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&nested)).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let words = not_converted(&mut s, &[deepest]);
    assert!(words.contains("nested too deeply"), "{words}");
}
