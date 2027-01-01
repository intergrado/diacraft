//! A line's end let go on a guide in the window: by the Line tool, and by a drag of an end of a line that is there. The pointer is given to egui as
//! a person's would be, and what is checked is the document it changed. Lengths are paper inches.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::snap::OPTIONS;
use egui::{Key, Modifiers};
use serde_json::{Map, Value, json};

use crate::edit::guides::guides::{add_guide, page_id, undo};
use crate::edit::text::editing::{at, click_at, drag_with, edit_window, key, shape_ids};
use crate::support::{Rest, Window, button, move_to, run_command};

pub(super) fn near_p(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3
}

fn value(w: &Window, id: u32, name: &str) -> f64 {
    let doc = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page_id(w)), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

pub(super) fn ends(w: &Window, id: u32) -> [(f64, f64); 2] {
    [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| (value(w, id, x), value(w, id, y)))
}

/// The parts of the line `id` that rows hold to guide `g`, in order.
pub(super) fn parts(w: &Window, id: u32, g: u32) -> Vec<u32> {
    let page = w.state().session().document().unwrap().page(page_id(w)).unwrap();
    let mut out: Vec<u32> = page.connects.iter().filter(|c| c.from_sheet == id && c.to_sheet == g).filter_map(|c| c.from_part).collect();
    out.sort_unstable();
    out
}

pub(super) fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The line's `ID`: the one shape of the page that is no guide.
pub(super) fn the_line(w: &Window, guides: &[u32]) -> u32 {
    shape_ids(w).into_iter().find(|id| !guides.contains(id)).expect("a line is drawn")
}

pub(super) fn glued(w: &Window) -> Value {
    w.state().window_state()["drawing"]["glued"].clone()
}

#[test]
fn a_line_drawn_from_one_guide_to_another_is_held_by_both() {
    let mut w = edit_window([1280.0, 900.0]);
    let (upright, level) = (add_guide(&mut w, "vertical", 3.0), add_guide(&mut w, "horizontal", 6.0));
    let before = steps(&w);
    run_command(&mut w, "tool.line", json!({}));
    let (from, to) = (at(&w, 3.03, 4.0), at(&w, 5.0, 5.97));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    assert_eq!(glued(&w), json!({"begin": {"guides": [upright]}, "end": {"guides": [level]}}), "the window says what the release would hold");
    button(&mut w, to, false);
    w.rest();
    let line = the_line(&w, &[upright, level]);
    assert_eq!((parts(&w, line, upright), parts(&w, line, level)), (vec![7, 8], vec![10, 11]));
    let [begin, end] = ends(&w, line);
    assert!(near_p((begin.0, end.1), (3.0, 6.0)), "{begin:?} {end:?}");
    assert_eq!(steps(&w), before + 1, "one step");
    // The guides take the ends along, one each.
    let page = page_id(&w);
    run_command(&mut w, "guide.move", json!({"page": page, "id": upright, "at": 2.0}));
    run_command(&mut w, "guide.move", json!({"page": page, "id": level, "at": 7.0}));
    assert!(near_p(ends(&w, line)[0], (2.0, begin.1)) && near_p(ends(&w, line)[1], (end.0, 7.0)), "{:?}", ends(&w, line));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_end_dragged_onto_a_guide_is_held_and_dragged_off_it_is_free() {
    let mut w = edit_window([1280.0, 900.0]);
    let guide = add_guide(&mut w, "horizontal", 6.0);
    let page = page_id(&w);
    run_command(&mut w, "shape.draw", json!({"page": page, "tool": "line", "points": [[2, 3], [5, 4]]}));
    let line = the_line(&w, &[guide]);
    w.state_mut().select(&[line]);
    w.rest();
    drag_with(&mut w, (5.0, 4.0), (5.0, 5.97), Modifiers::NONE);
    assert_eq!(parts(&w, line, guide), vec![10, 11]);
    assert!(near_p(ends(&w, line)[1], (ends(&w, line)[1].0, 6.0)), "{:?}", ends(&w, line));
    let held_at = ends(&w, line)[1];
    drag_with(&mut w, held_at, (5.0, 5.0), Modifiers::NONE);
    assert!(parts(&w, line, guide).is_empty(), "free again");
    undo(&mut w);
    assert_eq!(parts(&w, line, guide), vec![10, 11], "one Undo brings the hold back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_guide_dragged_takes_the_held_end_along_and_leaves_the_other() {
    let mut w = edit_window([1280.0, 900.0]);
    let guide = add_guide(&mut w, "horizontal", 6.0);
    let page = page_id(&w);
    run_command(&mut w, "shape.draw", json!({"page": page, "tool": "line", "points": [[2, 3], [5, 6]], "end": {"guides": [guide]}}));
    let line = the_line(&w, &[guide]);
    assert_eq!(parts(&w, line, guide), vec![10, 11]);
    let (from, to) = (at(&w, 7.0, 6.0), at(&w, 7.0, 5.0));
    drag_with(&mut w, (7.0, 6.0), (7.0, 5.0), Modifiers::NONE);
    assert!(from != to && near_p(ends(&w, line)[0], (2.0, 3.0)) && near_p(ends(&w, line)[1], (5.0, 5.0)), "{:?}", ends(&w, line));
    assert_eq!(parts(&w, line, guide), vec![10, 11]);
}

#[test]
fn with_alt_held_or_glue_off_the_line_tool_s_end_stays_free() {
    let mut w = edit_window([1280.0, 900.0]);
    let guide = add_guide(&mut w, "horizontal", 6.0);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.0, 5.97), Modifiers::ALT);
    let line = the_line(&w, &[guide]);
    assert!(parts(&w, line, guide).is_empty(), "Alt turns the snap off, and nothing is held");
    undo(&mut w);
    run_command(&mut w, "snap.set", json!({"glue": false}));
    drag_with(&mut w, (2.0, 3.0), (5.0, 5.97), Modifiers::NONE);
    let line = the_line(&w, &[guide]);
    assert!(parts(&w, line, guide).is_empty(), "Glue is off");
}

#[test]
fn a_connector_drawn_or_dragged_onto_a_guide_is_held_by_it() {
    let mut w = edit_window([1280.0, 900.0]);
    let guide = add_guide(&mut w, "horizontal", 6.0);
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.0, 5.97), Modifiers::NONE);
    let wire = the_line(&w, &[guide]);
    assert_eq!(parts(&w, wire, guide), vec![10, 11]);
    let end = ends(&w, wire)[1];
    assert!((end.1 - 6.0).abs() < 1.0e-6, "{end:?}");
    run_command(&mut w, "tool.pointer", json!({}));
    w.state_mut().select(&[wire]);
    w.rest();
    drag_with(&mut w, end, (6.0, 4.0), Modifiers::NONE);
    assert!(parts(&w, wire, guide).is_empty(), "dragged off it is free");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_hidden_guide_pulls_a_drawn_end_and_holds_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let guide = add_guide(&mut w, "horizontal", 6.0);
    run_command(&mut w, "view.guides", json!({"on": false}));
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.0, 5.97), Modifiers::NONE);
    let line = the_line(&w, &[guide]);
    assert!((ends(&w, line)[1].1 - 6.0).abs() < 1.0e-6, "pulled: {:?}", ends(&w, line));
    assert!(parts(&w, line, guide).is_empty(), "and not held");
}

#[test]
fn a_line_drawn_or_dragged_onto_a_slanted_guide_is_glued_to_a_point_of_it() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let guide = add_guide(&mut w, "horizontal", 5.0);
    let page = page_id(&w);
    run_command(&mut w, "guide.move", json!({"page": page, "id": guide, "pin": {"x": 4.25}}));
    run_command(&mut w, "guide.move", json!({"page": page, "id": guide, "angle": 30.0}));
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.5, 5.75), Modifiers::NONE);
    let line = the_line(&w, &[guide]);
    assert_eq!(parts(&w, line, guide), vec![12], "one row, to the point the glue adds");
    assert!(near_p(ends(&w, line)[1], (5.51226, 5.72877)), "{:?}", ends(&w, line));
    // Dragged off it is free, and dragged back glued again.
    run_command(&mut w, "tool.pointer", json!({}));
    w.state_mut().select(&[line]);
    w.rest();
    drag_with(&mut w, (5.51226, 5.72877), (7.0, 4.0), Modifiers::NONE);
    assert!(parts(&w, line, guide).is_empty(), "{:?}", ends(&w, line));
    drag_with(&mut w, (7.0, 4.0), (5.5, 5.75), Modifiers::NONE);
    assert_eq!(parts(&w, line, guide), vec![12]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Delete on one of two guides that cross leaves the end to the other: it stays where it is, and the other guide's drag takes it along.
#[test]
fn delete_on_a_guide_of_a_crossing_leaves_the_end_to_the_other_guide() {
    let mut w = edit_window([1280.0, 900.0]);
    let (upright, level) = (add_guide(&mut w, "vertical", 5.0), add_guide(&mut w, "horizontal", 6.0));
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (4.97, 5.97), Modifiers::NONE);
    let line = the_line(&w, &[upright, level]);
    assert_eq!((parts(&w, line, upright), parts(&w, line, level)), (vec![10], vec![11]), "held by both");
    run_command(&mut w, "tool.pointer", json!({}));
    click_at(&mut w, 5.0, 2.0);
    assert_eq!(w.state().selected_guide_id(), Some(upright));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(parts(&w, line, level), vec![10, 11], "the level guide holds it alone");
    assert!(near_p(ends(&w, line)[1], (5.0, 6.0)), "{:?}", ends(&w, line));
    drag_with(&mut w, (7.0, 6.0), (7.0, 7.0), Modifiers::NONE);
    assert!(near_p(ends(&w, line)[1], (5.0, 7.0)), "{:?}", ends(&w, line));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A connector let go on a corner that lies on a guide takes the whole of the shape, and the guide holds nothing of it.
#[test]
fn a_connector_let_go_on_a_corner_on_a_guide_takes_the_shape_and_not_the_guide() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    run_command(&mut w, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[2.0, 4.0], [4.0, 5.0]]}));
    let shape = shape_ids(&w)[0];
    let guide = add_guide(&mut w, "vertical", 4.0);
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (7.0, 7.0), (4.01, 5.01), Modifiers::NONE);
    let wire = the_line(&w, &[shape, guide]);
    let to: Vec<u32> =
        w.state().session().document().unwrap().page(page).unwrap().connects.iter().filter(|c| c.from_sheet == wire).map(|c| c.to_sheet).collect();
    assert!(!to.is_empty() && to.iter().all(|id| *id == shape), "glued to the shape alone: {to:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window with Guides alone ticked under Glue to, and under Snap to Guides and, where `vertices` says so, Shape vertices. A level guide of its page holds the end of a line at (5, 6). → the
/// window, the guide and the line.
fn held_line(vertices: bool) -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let is_on = |name: &str| matches!(name, "snap" | "glue" | "guides" | "glue_guides") || (vertices && name == "snap_vertices");
    let boxes: Map<String, Value> = OPTIONS.iter().map(|o| (o.name.to_owned(), json!(is_on(o.name)))).collect();
    run_command(&mut w, "snap.set", Value::Object(boxes));
    let guide = add_guide(&mut w, "horizontal", 6.0);
    let page = page_id(&w);
    run_command(&mut w, "shape.draw", json!({"page": page, "tool": "line", "points": [[2, 3], [5, 6]], "end": {"guides": [guide]}}));
    let line = the_line(&w, &[guide]);
    assert_eq!(parts(&w, line, guide), vec![10, 11], "the guide holds the line");
    // No stroke goes on from it.
    w.state_mut().select(&[]);
    w.rest();
    (w, guide, line)
}

/// The end of a line that a guide holds is a vertex. An end drawn onto it, or from it, goes there and is held by nothing, whatever draws it: it stays when the guide takes the line along. With
/// Shape vertices clear the guide holds it.
#[test]
fn an_end_drawn_on_the_held_end_of_a_line_is_free_whatever_draws_it() {
    // Three pixels from the end of the line, on the way to where the stroke comes from or goes.
    let (on, away) = ((5.03, 5.98), (8.0, 4.0));
    for tool in ["tool.line", "tool.arc", "tool.freeform", "tool.pencil", "tool.connector"] {
        for (begins, vertices) in [(false, true), (true, true), (false, false), (true, false)] {
            let what = format!("{tool}, the begin {begins}, Shape vertices {vertices}");
            let (mut w, guide, line) = held_line(vertices);
            run_command(&mut w, tool, json!({}));
            let (from, to) = if begins { (on, away) } else { (away, on) };
            drag_with(&mut w, from, to, Modifiers::NONE);
            let drawn = the_line(&w, &[guide, line]);
            let end = |w: &Window| ends(w, drawn)[usize::from(!begins)];
            let was = end(&w);
            let held = if begins { vec![7, 8] } else { vec![10, 11] };
            assert_eq!(parts(&w, drawn, guide), if vertices { Vec::new() } else { held }, "{what}");
            let page = page_id(&w);
            run_command(&mut w, "guide.move", json!({"page": page, "id": guide, "at": 5.0}));
            let stands = if vertices { (5.0, 6.0) } else { (was.0, 5.0) };
            assert!(near_p(end(&w), stands), "{what}: from {was:?} to {:?}", end(&w));
            assert!(near_p(ends(&w, line)[1], (5.0, 5.0)), "{what}: the line follows: {:?}", ends(&w, line));
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

#[test]
fn a_connector_s_end_dragged_onto_the_held_end_of_a_line_is_free() {
    for vertices in [true, false] {
        let (mut w, guide, line) = held_line(vertices);
        let page = page_id(&w);
        run_command(&mut w, "connector.add", json!({"page": page, "from": {"x": 8.0, "y": 2.5}, "to": {"x": 7.0, "y": 4.0}}));
        let wire = the_line(&w, &[guide, line]);
        w.state_mut().select(&[wire]);
        w.rest();
        drag_with(&mut w, (7.0, 4.0), (5.03, 5.98), Modifiers::NONE);
        let end = ends(&w, wire)[1];
        assert_eq!(parts(&w, wire, guide), if vertices { Vec::new() } else { vec![10, 11] }, "Shape vertices {vertices}: {end:?}");
        assert!(near_p(end, (if vertices { 5.0 } else { end.0 }, 6.0)), "Shape vertices {vertices}: {end:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
