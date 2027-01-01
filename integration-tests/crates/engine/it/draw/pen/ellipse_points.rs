//! An ellipse in Edit Points: four marks at the ends of its two axes; a drag turns and stretches it, the one `Ellipse` row
//! stays, the pin stays where it was and the box is fitted again. Lengths are paper inches from the page's left and bottom edges.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::pen::curve_points::{UNSEEN, inner_of, page_path, same_within};
use crate::draw::pen::draw_tools::{first_page, kinds, num_of, rows};
use crate::draw::pen::vertices::{at, refused, row_of, undo_label, vertices};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

/// The Ellipse tool's ellipse in the box from (1, 1) to (3, 2): 2 by 1 inches round (2, 1.5).
fn ellipse(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[1, 1], [3, 2]]})))
}

fn ends(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let listing = vertices(s, id);
    inner_of(&listing, 1)
}

fn move_end(s: &mut Session, id: u32, point: usize, (x, y): (f64, f64)) -> Json {
    run(s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "point": point, "x": x, "y": y}))
}

fn near_within(a: (f64, f64), b: (f64, f64), tolerance: f64) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) <= tolerance
}

/// The pin, as the cells have it.
fn pin(d: &Document, id: u32) -> (f64, f64) {
    (num_of(d, id, "PinX"), num_of(d, id, "PinY"))
}

#[test]
fn an_ellipse_lists_the_four_ends_of_its_axes_and_no_vertex_of_its_own() {
    let mut s = blank_session();
    let id = ellipse(&mut s);
    let listing = vertices(&mut s, id);
    assert_eq!(listing["sections"][0]["closed"], json!(true));
    let row = row_of(&listing, 0, 1);
    assert_eq!((row["kind"].as_str(), row["editable"].as_bool()), (Some("Ellipse"), Some(true)), "{listing}");
    assert!(row.get("control").is_none());
    assert!(near_within(at(row), (2.0, 1.5), 1.0e-6), "the centre is the row's place");
    let listed = inner_of(&listing, 1);
    let want = [(3.0, 1.5), (2.0, 2.0), (1.0, 1.5), (2.0, 1.0)];
    assert_eq!(listed.len(), 4, "{listing}");
    for (got, want) in listed.iter().zip(want) {
        assert!(near_within(*got, want, 1.0e-6), "{listed:?}");
    }
}

#[test]
fn dragging_the_right_end_up_turns_the_ellipse_and_fits_the_box_with_the_pin_where_it_was() {
    let mut s = blank_session();
    let id = ellipse(&mut s);
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let answer = move_end(&mut s, id, 1, (3.0, 1.875));
    assert_eq!(answer["changed"], json!(true));
    assert_eq!((s.history().unwrap().undo_len(), undo_label(&s).as_deref()), (steps + 1, Some("Edit Segment")));
    let d = doc(&s);
    // The dragged axis ends at the pointer; the other stays square to it with its own half length of 0.5 in.
    assert!((num_of(d, id, "Width") - 2.0306).abs() < 1.0e-3, "{}", num_of(d, id, "Width"));
    assert!((num_of(d, id, "Height") - 1.1997).abs() < 1.0e-3, "{}", num_of(d, id, "Height"));
    assert!(near_within(pin(d, id), pin(&before, id), 1.0e-9), "the pin stays: {:?}", pin(d, id));
    assert_eq!(kinds(d, id), ["Ellipse"]);
    let row = &rows(d, id)[0].1;
    let (width, height) = (num_of(d, id, "Width"), num_of(d, id, "Height"));
    assert!((row["X"] / width - 0.5).abs() < 1.0e-6 && (row["Y"] / height - 0.5).abs() < 1.0e-6, "the centre keeps its shares");
    let listed = ends(&mut s, id);
    let along = (1.0 / 1.0_f64.hypot(0.375), 0.375 / 1.0_f64.hypot(0.375));
    let want = [(3.0, 1.875), (2.0 - 0.5 * along.1, 1.5 + 0.5 * along.0), (1.0, 1.125), (2.0 + 0.5 * along.1, 1.5 - 0.5 * along.0)];
    for (got, want) in listed.iter().zip(want) {
        assert!(near_within(*got, want, 1.0e-6), "{listed:?} against {want:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*doc(&s), before);
}

#[test]
fn each_end_moves_its_own_axis_and_the_other_stays_square_to_it_with_its_length() {
    let centre = (2.0, 1.5);
    let mirrored = |p: (f64, f64)| (2.0 * centre.0 - p.0, 2.0 * centre.1 - p.1);
    for (point, to) in [(2, (2.25, 2.3)), (3, (0.5, 1.2)), (4, (1.7, 0.4)), (1, (3.6, 1.0))] {
        let mut s = blank_session();
        let id = ellipse(&mut s);
        move_end(&mut s, id, point, to);
        let listed = ends(&mut s, id);
        let (mine, other) = (point - 1, point % 4);
        assert!(near_within(listed[mine], to, 1.0e-6), "end {point} at {:?}", listed[mine]);
        assert!(near_within(listed[(mine + 2) % 4], mirrored(to), 1.0e-6), "and the far end mirrors it");
        let (u, v) = ((listed[mine].0 - centre.0, listed[mine].1 - centre.1), (listed[other].0 - centre.0, listed[other].1 - centre.1));
        assert!((u.0 * v.0 + u.1 * v.1).abs() < 1.0e-6, "square: {u:?} {v:?}");
        // The end that was not dragged keeps its half length: 0.5 for ends 1 and 3, 1 for ends 2 and 4.
        let half = if point % 2 == 1 { 0.5 } else { 1.0 };
        assert!((v.0.hypot(v.1) - half).abs() < 1.0e-6, "end {point}: the other half axis is {}", v.0.hypot(v.1));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_turned_and_flipped_ellipse_puts_the_end_where_it_is_let_go_and_keeps_its_place() {
    let mut s = blank_session();
    let id = ellipse(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 30}));
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    let was = ends(&mut s, id);
    let target = (was[1].0 + 0.3, was[1].1 + 0.4);
    move_end(&mut s, id, 2, target);
    let now = ends(&mut s, id);
    assert!(near_within(now[1], target, 1.0e-6), "{:?} against {target:?}", now[1]);
    let centre = (2.0, 1.5);
    let u = (now[1].0 - centre.0, now[1].1 - centre.1);
    let v = (now[0].0 - centre.0, now[0].1 - centre.1);
    assert!((u.0 * v.0 + u.1 * v.1).abs() < 1.0e-6 && (v.0.hypot(v.1) - 1.0).abs() < 1.0e-6, "{now:?}");
    assert!(near_within(pin(doc(&s), id), centre, 1.0e-6), "the box of a turned curve is found to a millionth of an inch: {:?}", pin(doc(&s), id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drag_that_leaves_an_axis_no_length_and_a_call_with_no_end_are_refused_in_words() {
    let mut s = blank_session();
    let id = ellipse(&mut s);
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "point": 1, "x": 2, "y": 1.5}));
    assert!(words.contains("no length"), "{words}");
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "x": 3, "y": 2}));
    assert!(words.contains("no vertex") && words.contains("point"), "{words}");
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "point": 5, "x": 3, "y": 2}));
    assert!(words.contains("control point"), "{words}");
}

#[test]
fn a_guarded_end_and_locked_vertices_refuse_in_words() {
    let mut s = blank_session();
    let id = ellipse(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Geometry1.A1", "formula": "GUARD(Width*1)"}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "point": 2, "x": 2, "y": 2.5}));
    assert!(words.contains("Geometry1.A1") && words.contains("GUARD"), "{words}");
    assert_eq!(row_of(&vertices(&mut s, id), 0, 1)["editable"], json!(false));
    let other = ellipse(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "LockVtxEdit", "formula": "1"}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": other, "section": 0, "row": 1, "point": 1, "x": 4, "y": 2}));
    assert!(words.contains("LockVtxEdit"), "{words}");
}

#[test]
fn a_reshaped_ellipse_is_the_same_after_a_save_in_every_format() {
    let mut s = blank_session();
    let id = ellipse(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 20}));
    move_end(&mut s, id, 2, (2.4, 2.4));
    let kept = page_path(doc(&s), id);
    let dir = Dir::new();
    for name in ["ellipse.vsdx", "ellipse.odg", "ellipse.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let back = opened(&path);
        let d = doc(&back);
        let shape = d.page(first_page(d)).unwrap().shapes.get(0).unwrap().id;
        assert_eq!(kinds(d, shape), ["Ellipse"], "{name}");
        assert!(same_within(&page_path(d, shape), &kept, UNSEEN), "{name}: {:?} against {kept:?}", page_path(d, shape));
    }
}
