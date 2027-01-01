//! Align Shapes (`shape.align_shapes`, in with its vector, and `docs/commands/shapes.md`): both directions in one step, the
//! guide that holds the shapes, and `guide.move` with the shapes selected beside its guides.
//!
//! Numbers are paper inches on a page of the default scale.

use diacraft_doc::Owner;
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

/// The box of a shape on page 1: (left, bottom, right, top).
fn box_of(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let c = shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"));
    let (xs, ys): (Vec<f64>, Vec<f64>) = c.iter().copied().unzip();
    let low = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let high = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (low(&xs), low(&ys), high(&xs), high(&ys))
}

fn middle_of(s: &Session, id: u32) -> (f64, f64) {
    let b = box_of(s, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

fn assert_middles(s: &Session, ids: &[u32], want: &[(f64, f64)]) {
    for (&id, &(x, y)) in ids.iter().zip(want) {
        let got = middle_of(s, id);
        assert!(near(got.0, x) && near(got.1, y), "shape {id}: {got:?}, want ({x}, {y})");
    }
}

/// A 1 by 1 rectangle with its middle at (`x`, `y`).
fn square(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "legacy.rectangle", x, y);
    run(s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": y - 0.5, "width": 1.0, "height": 1.0}));
    id
}

/// The vector's three squares, drawn in the order A (2, 2), B (4, 5), C (6, 8).
fn three() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let a = square(&mut s, 2.0, 2.0);
    let b = square(&mut s, 4.0, 5.0);
    let c = square(&mut s, 6.0, 8.0);
    (s, [a, b, c])
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn label(s: &Session) -> Option<&str> {
    s.history().and_then(|h| h.next_undo_label())
}

fn align(s: &mut Session, ids: &[u32], horizontal: &str, vertical: &str, guide: bool) -> Value {
    run(s, "shape.align_shapes", json!({"ids": ids, "horizontal": horizontal, "vertical": vertical, "guide": guide}))
}

fn list(value: &Value) -> Vec<u32> {
    value.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|n| u32::try_from(n).unwrap()).collect()
}

fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = doc(s);
    let at = doc.find_shape(Owner::Page(1), id)?;
    doc.shape(&at)?.sheet.cell(name)?.formula.text().map(str::to_owned)
}

/// The one guide or guide point of page 1: its `ID` and (x, y). A line guide has only its own axis, the other 0.
fn the_guide(s: &mut Session) -> (u32, (f64, f64)) {
    let answer = run(s, "guide.list", json!({"page": 1}));
    let points = answer["points"].as_array().cloned().unwrap_or_default();
    if let [point] = points.as_slice() {
        return (id_of(point), (point["x"].as_f64().unwrap(), point["y"].as_f64().unwrap()));
    }
    let lines = answer["guides"].as_array().cloned().unwrap_or_default();
    let [line] = lines.as_slice() else { panic!("one guide: {answer}") };
    let at = line["at"].as_f64().unwrap();
    let upright = line["orientation"] == "vertical";
    (id_of(line), if upright { (at, 0.0) } else { (0.0, at) })
}

#[test]
fn v1_top_and_left_put_the_others_on_the_shape_that_stays_in_one_step() {
    let (mut s, [a, b, c]) = three();
    let before = steps(&s);
    let answer = align(&mut s, &[b, a, c], "left", "top", false);
    assert_eq!(answer["moved"], 2, "{answer}");
    assert_middles(&s, &[a, b, c], &[(4.0, 5.0); 3]);
    assert_eq!((steps(&s), label(&s)), (before + 1, Some("Align Shapes")), "one step for both directions");
    assert!(answer.get("guides").is_none(), "no guide asked for: {answer}");
    run(&mut s, "edit.undo", json!({}));
    assert_middles(&s, &[a, b, c], &[(2.0, 2.0), (4.0, 5.0), (6.0, 8.0)]);
    check_session(&s).unwrap();
}

#[test]
fn v1_with_the_guide_one_point_holds_all_three_and_moves_them() {
    let (mut s, [a, b, c]) = three();
    let before = steps(&s);
    let answer = align(&mut s, &[b, a, c], "left", "top", true);
    let (guide, at) = the_guide(&mut s);
    assert!(near(at.0, 3.5) && near(at.1, 5.5), "the point is at the corner of B: {at:?}");
    assert_eq!(list(&answer["guides"]), vec![guide], "{answer}");
    let mut held = list(&answer["held"]);
    held.sort_unstable();
    assert_eq!((held, list(&answer["loose"])), (vec![a, b, c], vec![]), "every shape, the one that stays too");
    assert_eq!(steps(&s), before + 1, "one step for the move, the guide and the glue");
    run(&mut s, "guide.move", json!({"id": guide, "x": 4.5, "y": 5.5}));
    assert_middles(&s, &[a, b, c], &[(5.0, 5.0); 3]);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_middles(&s, &[a, b, c], &[(2.0, 2.0), (4.0, 5.0), (6.0, 8.0)]);
    assert!(run(&mut s, "guide.list", json!({"page": 1}))["points"].as_array().unwrap().is_empty(), "one Undo takes the guide too");
    check_session(&s).unwrap();
}

#[test]
fn v1_left_alone_with_the_guide_is_an_upright_line_that_holds_the_left_sides() {
    let (mut s, [a, b, c]) = three();
    align(&mut s, &[b, a, c], "left", "none", true);
    assert_middles(&s, &[a, b, c], &[(4.0, 2.0), (4.0, 5.0), (4.0, 8.0)]);
    let (guide, at) = the_guide(&mut s);
    assert!(near(at.0, 3.5), "upright at B's left side: {at:?}");
    run(&mut s, "guide.move", json!({"id": guide, "at": 4.5}));
    assert_middles(&s, &[a, b, c], &[(5.0, 2.0), (5.0, 5.0), (5.0, 8.0)]);
    check_session(&s).unwrap();
}

#[test]
fn a_level_line_guide_holds_the_tops_the_middles_or_the_bottoms() {
    for (way, line) in [("top", 5.5), ("middle", 5.0), ("bottom", 4.5)] {
        let (mut s, [a, b, c]) = three();
        align(&mut s, &[b, a, c], "none", way, true);
        let (guide, at) = the_guide(&mut s);
        assert!(near(at.1, line), "{way}: level at {line}: {at:?}");
        run(&mut s, "guide.move", json!({"id": guide, "at": line + 1.0}));
        assert_middles(&s, &[a, b, c], &[(2.0, 6.0), (4.0, 6.0), (6.0, 6.0)]);
    }
}

/// With the guide box ticked and one direction alone, Align Shapes makes a line guide at the primary's side and holds every shape to it by that alignment cell; no guide point is
/// made, and the move, the guide and the holds are one step in Undo, Align Shapes.
#[test]
fn one_direction_alone_with_the_guide_makes_a_line_that_holds_the_alignment_cell_in_one_undo_step() {
    for (horizontal, vertical, orientation, cell, at) in
        [("none", "top", "horizontal", "AlignTop", 5.5), ("left", "none", "vertical", "AlignLeft", 3.5)]
    {
        let (mut s, [a, b, c]) = three();
        let before = steps(&s);
        let answer = align(&mut s, &[b, a, c], horizontal, vertical, true);
        let listed = run(&mut s, "guide.list", json!({"page": 1}));
        assert!(
            listed["points"].as_array().is_some_and(|points| points.is_empty()),
            "{cell}: no guide point where one direction is chosen: {listed}"
        );
        let lines = listed["guides"].as_array().unwrap();
        let [line] = lines.as_slice() else { panic!("{cell}: one line guide: {listed}") };
        assert_eq!(line["orientation"].as_str(), Some(orientation), "{cell}: {line}");
        let at_got = line["at"].as_f64().unwrap();
        assert!(near(at_got, at), "{cell}: the guide at {at}: {listed}");
        let guide = id_of(line);
        assert_eq!(list(&answer["guides"]), vec![guide], "{answer}");
        for id in [a, b, c] {
            let held = formula(&s, id, cell).unwrap_or_else(|| panic!("{cell} of {id} has no formula"));
            assert!(held.contains(&format!("Sheet.{guide}!")), "{cell} of {id} holds the guide: {held}");
        }
        assert_eq!((steps(&s), label(&s)), (before + 1, Some("Align Shapes")), "one step for the move, the guide and the holds");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(steps(&s), before, "one Undo takes all back");
        assert_middles(&s, &[a, b, c], &[(2.0, 2.0), (4.0, 5.0), (6.0, 8.0)]);
        let after = run(&mut s, "guide.list", json!({"page": 1}));
        assert!(
            after["guides"].as_array().is_some_and(|guides| guides.is_empty()) && after["points"].as_array().is_some_and(|points| points.is_empty()),
            "{cell}: Undo removes the guide: {after}"
        );
        check_session(&s).unwrap();
    }
}

#[test]
fn none_twice_changes_nothing_and_makes_no_step_and_no_guide() {
    let (mut s, [a, b, c]) = three();
    let (before, was) = (steps(&s), snapshot(&s));
    let answer = align(&mut s, &[b, a, c], "none", "none", true);
    assert_eq!(answer["moved"], 0, "{answer}");
    // The journal records the call, which changed nothing: the drawing, its revision and its steps are what they were.
    let now = snapshot(&s);
    assert_eq!((steps(&s), now.revision, now.document), (before, was.revision, was.document), "no step, no guide, nothing moved");
}

#[test]
fn a_shape_no_guide_can_hold_is_aligned_and_listed_not_held() {
    let mut s = blank_session();
    let stays = square(&mut s, 2.0, 8.0);
    let free = square(&mut s, 5.0, 6.0);
    let turned = square(&mut s, 5.0, 4.0);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "by": 30.0}));
    let locked = square(&mut s, 6.0, 2.0);
    run(&mut s, "sheet.set_cell", json!({"id": locked, "page": 1, "cell": "LockMoveX", "formula": "1"}));
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5.0, 1.0], [7.0, 1.5]]})));
    let answer = align(&mut s, &[stays, free, turned, locked, line], "left", "none", true);
    let (mut held, mut loose) = (list(&answer["held"]), list(&answer["loose"]));
    held.sort_unstable();
    loose.sort_unstable();
    assert_eq!(held, [stays, free, turned], "{answer}");
    assert_eq!(loose, [locked, line], "the locked shape and the line: {answer}");
    let left = box_of(&s, stays).0;
    assert!(near(box_of(&s, free).0, left) && near(box_of(&s, turned).0, left) && near(box_of(&s, line).0, left), "aligned where they can be");
    assert!(near(middle_of(&s, locked).0, 6.0), "the lock holds it across");
    assert_eq!(answer["locked"], json!([locked]), "{answer}");
    check_session(&s).unwrap();
}

#[test]
fn a_connector_glued_at_both_ends_is_neither_held_nor_counted() {
    let mut s = blank_session();
    let a = square(&mut s, 2.0, 8.0);
    let b = square(&mut s, 5.0, 4.0);
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let answer = align(&mut s, &[a, b, wire], "left", "none", true);
    let mut held = list(&answer["held"]);
    held.sort_unstable();
    assert_eq!((held, list(&answer["loose"])), (vec![a, b], vec![]), "{answer}");
    check_session(&s).unwrap();
}

#[test]
fn a_hold_across_the_other_direction_stays_with_a_line_guide() {
    let (mut s, [a, b, _]) = three();
    align(&mut s, &[a, b], "none", "bottom", true);
    let (level, _) = the_guide(&mut s);
    let answer = align(&mut s, &[a, b], "left", "none", true);
    let upright = list(&answer["guides"])[0];
    assert_ne!(level, upright);
    run(&mut s, "guide.move", json!({"id": level, "at": 2.5}));
    assert!(near(box_of(&s, a).1, 2.5) && near(box_of(&s, b).1, 2.5), "the level guide still holds them");
    run(&mut s, "guide.move", json!({"id": upright, "at": 3.0}));
    assert!(near(box_of(&s, a).0, 3.0) && near(box_of(&s, b).0, 3.0), "and the upright one holds them");
    check_session(&s).unwrap();
}

#[test]
fn a_point_holds_more_shapes_than_half_a_command_names() {
    let mut s = blank_session();
    let first = square(&mut s, 1.0, 5.0);
    let array = json!({"ids": [first], "rows": 1, "row_spacing": 0.0, "columns": 2501, "column_spacing": 0.01, "between": "centers", "match_rotation": false});
    let mut ids = vec![first];
    ids.extend(list(&run(&mut s, "shape.array", array)["ids"]));
    let answer = align(&mut s, &ids, "left", "top", true);
    assert_eq!((list(&answer["held"]).len(), list(&answer["loose"]).len()), (2501, 0), "every shape is held on both axes");
}

#[test]
fn a_shape_on_a_locked_layer_refuses_the_call_and_changes_nothing() {
    let (mut s, [a, b, c]) = three();
    run(&mut s, "layer.add", json!({"name": "Walls"}));
    run(&mut s, "layer.assign", json!({"ids": [c], "layers": ["Walls"]}));
    run(&mut s, "layer.set", json!({"layer": "Walls", "lock": true}));
    let was = snapshot(&s);
    let refused = s.execute("shape.align_shapes", &json!({"ids": [a, b, c], "horizontal": "left", "guide": true})).unwrap_err();
    assert!(refused.to_string().contains("Walls"), "{refused}");
    assert_eq!(snapshot(&s), was);
}

#[test]
fn one_shape_and_a_guide_are_refused_in_words() {
    let (mut s, [a, ..]) = three();
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 1.0})));
    for ids in [vec![a], vec![a, guide]] {
        let was = snapshot(&s);
        let refused = s.execute("shape.align_shapes", &json!({"ids": ids, "horizontal": "left"})).unwrap_err();
        assert!(matches!(refused, EngineError::Failed { .. }) && refused.to_string().contains("two shapes or more"), "{refused}");
        assert_eq!(snapshot(&s), was);
    }
}

/// Two shapes held to an upright guide at x 1.5 and a free one; the guide moves with `shapes` naming one held shape and the free one.
#[test]
fn guide_move_with_shapes_takes_a_held_shape_once_and_keeps_it_held() {
    let mut s = blank_session();
    let a = square(&mut s, 2.0, 8.0);
    let other = square(&mut s, 4.0, 5.0);
    let free = square(&mut s, 6.0, 2.0);
    let answer = align(&mut s, &[a, other], "left", "none", true);
    let guide = list(&answer["guides"])[0];
    let before = steps(&s);
    run(&mut s, "guide.move", json!({"ids": [guide], "shapes": [a, free], "dx": 1.0, "dy": 0.5}));
    assert_eq!((steps(&s), label(&s)), (before + 1, Some("Move Objects")), "one step");
    assert_middles(&s, &[a, free, other], &[(3.0, 8.5), (7.0, 2.5), (3.0, 5.0)]);
    assert!(near(the_guide(&mut s).1.0, 2.5));
    run(&mut s, "guide.move", json!({"id": guide, "at": 3.5}));
    assert_middles(&s, &[a, other], &[(4.0, 8.5), (4.0, 5.0)]);
    check_session(&s).unwrap();
}

#[test]
fn guide_move_with_shapes_takes_a_shape_held_to_a_point_once() {
    let mut s = blank_session();
    let a = square(&mut s, 2.0, 8.0);
    let b = square(&mut s, 4.0, 5.0);
    let answer = align(&mut s, &[a, b], "center", "middle", true);
    let point = list(&answer["guides"])[0];
    run(&mut s, "guide.move", json!({"ids": [point], "shapes": [a, b], "dx": 1.0, "dy": -1.0}));
    assert_middles(&s, &[a, b], &[(3.0, 7.0); 2]);
    run(&mut s, "guide.move", json!({"id": point, "x": 5.0, "y": 5.0}));
    assert_middles(&s, &[a, b], &[(5.0, 5.0); 2]);
    check_session(&s).unwrap();
}

/// A turned and a flipped shape are held to the guide by the side aligned, and go with it.
#[test]
fn a_turned_and_a_flipped_shape_are_held_to_the_guide_and_go_with_it() {
    let (mut s, [a, b, c]) = three();
    run(&mut s, "shape.rotate", json!({"ids": [a], "by": 30.0}));
    run(&mut s, "shape.flip", json!({"ids": [c], "axis": "horizontal"}));
    let answer = align(&mut s, &[b, a, c], "left", "none", true);
    assert_eq!((list(&answer["held"]).len(), list(&answer["loose"])), (3, vec![]), "{answer}");
    let (guide, at) = the_guide(&mut s);
    run(&mut s, "guide.move", json!({"id": guide, "at": at.0 + 1.0}));
    for id in [a, b, c] {
        assert!(near(box_of(&s, id).0, at.0 + 1.0), "shape {id} left the guide: {:?}", box_of(&s, id));
    }
    check_session(&s).unwrap();
}
