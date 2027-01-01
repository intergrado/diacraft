//! A bent segment stays a bend (with its 0.3.1 changes): no place straightens it, a new bend writes `C` 0 and a `D` that is a share of the shape's box so that a
//! stretch takes it along, a flat bend draws the chord and every reader of the path takes it so, and the first vertex of a closed path goes with the side the reference takes.
//! Lengths are paper inches from the page's left and bottom edges on a Letter page at 1:1.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::pen::vertices::on_outline;
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{flag, kinds, near, near_p, num_of, on_page, rows};
use crate::draw::pen::drawn_arcs::{as_arc_to, quarter_stroke, tool_bow};
use crate::draw::pen::vertices::{at, open_path, refused, row_formula, row_of, segment_distance, triangle, undo_label, vertices};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

fn draw(s: &mut Session, tool: &str, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

fn draw_on(s: &mut Session, id: u32, points: Json) {
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": points, "continue": id}));
}

/// An open path whose first segment is slanted: (1,1) to (3,2) to (5,2).
fn slanted(s: &mut Session) -> u32 {
    let id = draw(s, "line", json!([[1, 1], [3, 2]]));
    draw_on(s, id, json!([[3, 2], [5, 2]]));
    id
}

fn bend(s: &mut Session, id: u32, row: u64, (x, y): (f64, f64)) {
    run(s, "shape.segment_bend", json!({"id": id, "section": 0, "row": row, "x": x, "y": y}));
}

/// Where the round mark of a row stands.
fn control(s: &mut Session, id: u32, row: u64) -> (f64, f64) {
    let listing = vertices(s, id);
    at(&row_of(&listing, 0, row)["control"])
}

/// The distance from `p` to the drawn path.
fn off(d: &Document, id: u32, p: (f64, f64)) -> f64 {
    on_page(d, id).windows(2).map(|w| segment_distance(p, w[0], w[1])).fold(f64::INFINITY, f64::min)
}

/// Every drawn point of the first segment lies on the chord from `a` to `b`: the path's points up to the one at `b`.
fn first_segment_is_the_chord(d: &Document, id: u32, a: (f64, f64), b: (f64, f64)) {
    let path = on_page(d, id);
    let end = path.iter().position(|p| segment_distance(*p, b, b) < 1.0e-6).expect("the path reaches the second vertex");
    for p in &path[..=end] {
        assert!(segment_distance(*p, a, b) < 1.0e-5, "{p:?} is off the chord: {path:?}");
    }
}

#[test]
fn a_bend_let_go_on_the_chord_of_a_slanted_segment_stays_an_arc_that_draws_the_chord() {
    let mut s = blank_session();
    let id = slanted(&mut s);
    // A place on the chord, not its middle: the row becomes an arc with its control point there.
    bend(&mut s, id, 2, (1.5, 1.25));
    assert_eq!(undo_label(&s).as_deref(), Some("Edit Segment"));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo", "LineTo"]);
    assert!(near_p(control(&mut s, id, 2), (1.5, 1.25)), "the mark stays where it was let go");
    first_segment_is_the_chord(doc(&s), id, (1.0, 1.0), (3.0, 2.0));
    // Bent out and brought back to the chord it is still an arc, flat.
    bend(&mut s, id, 2, (1.8, 2.2));
    bend(&mut s, id, 2, (2.0, 1.5));
    assert_eq!(kinds(doc(&s), id)[1], "EllipticalArcTo");
    assert!(near_p(control(&mut s, id, 2), (2.0, 1.5)));
    first_segment_is_the_chord(doc(&s), id, (1.0, 1.0), (3.0, 2.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_bend_at_the_middle_of_a_straight_segment_changes_nothing() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": 2, "y": 1}));
    assert_eq!(r["changed"], json!(false));
    assert_eq!(s.history().unwrap().undo_len(), steps, "no step");
    assert_eq!(kinds(doc(&s), id)[1], "LineTo");
}

#[test]
fn a_new_bend_is_a_circle_with_c_0_and_d_a_share_of_the_box_so_a_wider_shape_stretches_it() {
    let mut s = blank_session();
    let id = open_path(&mut s);
    bend(&mut s, id, 2, (2.0, 0.0));
    let d = doc(&s);
    assert_eq!((rows(d, id)[1].1["C"], row_formula(d, id, 2, "C")), (0.0, None), "the constant 0");
    let ratio = row_formula(d, id, 2, "D").expect("D");
    assert!(ratio.starts_with("Width/Height*"), "D follows the box: {ratio}");
    assert!(near(rows(d, id)[1].1["D"], 1.0), "a circle now");
    let before = on_page(d, id);
    let left = num_of(d, id, "PinX") - num_of(d, id, "LocPinX");
    let bottom = num_of(d, id, "PinY") - num_of(d, id, "LocPinY");
    let (width, height) = (num_of(d, id, "Width"), num_of(d, id, "Height"));
    // Twice as wide, as high: every point of the curve goes twice as far from the left edge.
    run(&mut s, "shape.resize", json!({"id": id, "x": left, "y": bottom, "width": 2.0 * width, "height": height}));
    let d = doc(&s);
    assert!(near(rows(d, id)[1].1["D"], 2.0), "the ratio follows the box: {:?}", rows(d, id)[1]);
    for p in &before {
        let wider = (left + 2.0 * (p.0 - left), p.1);
        assert!(off(d, id, wider) < 0.002, "{p:?} stretched to {wider:?} is {} off", off(d, id, wider));
    }
    assert!(near_p(control(&mut s, id, 2), (left + 2.0 * (2.0 - left), 0.0)), "the control point is at its share still");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_new_bend_of_a_slanted_segment_has_c_0_and_a_bend_of_an_arc_keeps_its_axis_and_ratio() {
    let mut s = blank_session();
    let id = slanted(&mut s);
    bend(&mut s, id, 2, (1.5, 2.0));
    let d = doc(&s);
    assert_eq!((rows(d, id)[1].1["C"], row_formula(d, id, 2, "C")), (0.0, None), "the constant 0, not the chord's angle");
    assert!(near(rows(d, id)[1].1["D"], 1.0));
    run(&mut s, "shape.arc_eccentricity", json!({"id": id, "section": 0, "row": 2, "angle": 30, "ratio": 2}));
    let (angle, ratio) = (rows(doc(&s), id)[1].1["C"], rows(doc(&s), id)[1].1["D"]);
    bend(&mut s, id, 2, (1.5, 2.25));
    let after = &rows(doc(&s), id)[1].1;
    assert!(near(after["C"], angle) && near(after["D"], ratio), "{after:?}: the arc keeps its own C and D");
}

#[test]
fn bending_a_drawn_line_writes_d_as_a_share_of_its_box() {
    let mut s = blank_session();
    let id = draw(&mut s, "line", json!([[2, 3], [6, 3]]));
    bend(&mut s, id, 2, (4.0, 4.0));
    let ratio = row_formula(doc(&s), id, 2, "D").expect("D");
    assert!(ratio.starts_with("Width/Height*"), "{ratio}");
    assert!(near(rows(doc(&s), id)[1].1["D"], 1.0));
    // Flat again, the box has no height and `D` is the number: the curve is the chord.
    bend(&mut s, id, 2, (4.0, 3.0));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo"]);
    assert_eq!(num_of(doc(&s), id, "Height"), 0.0);
    first_segment_is_the_chord(doc(&s), id, (2.0, 3.0), (6.0, 3.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_circular_arc_bent_to_its_chord_is_an_arcto_of_bow_0() {
    let mut s = blank_session();
    let id = draw(&mut s, "pencil", json!(quarter_stroke([1.0, 1.0], [5.0, 1.0])));
    as_arc_to(&mut s, id, 2, tool_bow((1.0, 1.0), (5.0, 1.0)));
    bend(&mut s, id, 2, (3.0, 1.0));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "ArcTo"]);
    assert!(near(rows(doc(&s), id)[1].1["A"], 0.0), "{:?}", rows(doc(&s), id)[1]);
    first_segment_is_the_chord(doc(&s), id, (1.0, 1.0), (5.0, 1.0));
}

#[test]
fn ctrl_click_on_a_flat_arc_splits_it_into_two_flat_arcs() {
    let mut s = blank_session();
    let id = slanted(&mut s);
    bend(&mut s, id, 2, (1.5, 1.25));
    assert!(on_outline(doc(&s), 1, id, (2.0, 1.5), 0.05), "the outline is the chord");
    assert!(!on_outline(doc(&s), 1, id, (1.8, 2.2), 0.05));
    run(&mut s, "shape.vertex_add", json!({"id": id, "section": 0, "x": 2.0, "y": 1.5}));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo", "EllipticalArcTo", "LineTo"]);
    first_segment_is_the_chord(doc(&s), id, (1.0, 1.0), (2.0, 1.5));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_flat_arc_and_a_bent_one_are_saved_and_opened_again_in_diacraft_vsdx_and_odg() {
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let id = open_path(&mut s);
        bend(&mut s, id, 2, (1.5, 1.0));
        bend(&mut s, id, 3, (3.5, 1.5));
        let (want_kinds, want_path) = (kinds(doc(&s), id), on_page(doc(&s), id));
        assert_eq!(want_kinds, ["MoveTo", "EllipticalArcTo", "EllipticalArcTo", "LineTo"]);
        let path = dir.path(&format!("bent.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = opened(&path);
        assert_eq!(kinds(doc(&again), id), want_kinds, "{ext}: the rows");
        let got = on_page(doc(&again), id);
        for p in &want_path {
            assert!(got.windows(2).any(|w| segment_distance(*p, w[0], w[1]) < 0.002), "{ext}: {p:?} is not drawn: {got:?}");
        }
        assert!(near_p(control(&mut again, id, 2), (1.5, 1.0)), "{ext}: the flat arc's mark");
        let ratio = row_formula(doc(&again), id, 3, "D").unwrap_or_default();
        assert!(ratio.starts_with("Width/Height*"), "{ext}: D follows the box still: {ratio}");
        bend(&mut again, id, 3, (3.75, 1.5));
        assert_eq!(check_session(&again), Ok(()), "{ext}");
    }
}

#[test]
fn a_flat_arc_is_drawn_as_the_chord_in_a_drawio_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = slanted(&mut s);
    bend(&mut s, id, 2, (1.5, 1.25));
    let path = dir.path("flat.drawio");
    run(&mut s, "file.save_as", json!({"path": path}));
    let again = opened(&path);
    let shapes = &doc(&again).pages.iter().next().expect("a page").shapes;
    assert_eq!(shapes.iter().count(), 1);
    let made = shapes.iter().next().expect("the shape").id;
    // The reader of the file keeps the places to a few decimals: every drawn point lies near the two straight segments.
    let path = on_page(doc(&again), made);
    for p in &path {
        let chord = segment_distance(*p, (1.0, 1.0), (3.0, 2.0)).min(segment_distance(*p, (3.0, 2.0), (5.0, 2.0)));
        assert!(chord < 0.01, "{p:?} is off the chord: {path:?}");
    }
}

// ----: the first vertex of a closed path ---------------------------------------------------------------------------------------

/// The vertices of the path in row order, with its closing row.
fn corners(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let listing = vertices(s, id);
    listing["sections"][0]["rows"].as_array().unwrap().iter().map(at).collect()
}

#[test]
fn ep_r14_the_first_corner_of_a_closed_triangle_leaves_the_corner_before_it_the_first() {
    for row in [1, 4] {
        let mut s = blank_session();
        let id = triangle(&mut s);
        run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": row}));
        assert_eq!(undo_label(&s).as_deref(), Some("Delete"));
        let got = corners(&mut s, id);
        for (g, w) in got.iter().zip([(2.0, 2.0), (3.0, 1.0), (2.0, 2.0)]) {
            assert!(near_p(*g, w), "row {row}: {got:?}");
        }
        let d = doc(&s);
        assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo"]);
        assert_eq!(flag(d, id, "NoFill"), 0.0, "still closed and filled");
        assert!(near(num_of(d, id, "Width"), 1.0) && near(num_of(d, id, "Height"), 1.0), "the box is fitted");
        assert!(near(num_of(d, id, "PinX"), 2.5) && near(num_of(d, id, "PinY"), 1.5));
        let closing = rows_ix(&mut s, id);
        let d = doc(&s);
        assert_eq!(row_formula(d, id, closing, "X").as_deref(), Some("Geometry1.X1"), "the closing row is still the first one's");
        assert_eq!(row_formula(d, id, closing, "Y").as_deref(), Some("Geometry1.Y1"));
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// The `IX` of the last row of the path.
fn rows_ix(s: &mut Session, id: u32) -> u32 {
    let listing = vertices(s, id);
    let last = listing["sections"][0]["rows"].as_array().unwrap().last().unwrap()["row"].as_u64().unwrap();
    u32::try_from(last).unwrap()
}

#[test]
fn ep_r14_the_sides_left_of_a_closed_path_of_four_keep_their_curves() {
    let mut s = blank_session();
    let id = draw(&mut s, "line", json!([[1, 1], [3, 1]]));
    draw_on(&mut s, id, json!([[3, 1], [3, 3]]));
    draw_on(&mut s, id, json!([[3, 3], [1, 3]]));
    run(&mut s, "shape.close", json!({"id": id}));
    // The third side, (3,3) to (1,3), is bent out above.
    bend(&mut s, id, 4, (2.0, 3.5));
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 1}));
    let got = corners(&mut s, id);
    for (g, w) in got.iter().zip([(1.0, 3.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)]) {
        assert!(near_p(*g, w), "{got:?}");
    }
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo", "LineTo", "EllipticalArcTo"]);
    let closing = rows_ix(&mut s, id);
    assert!(near_p(control(&mut s, id, closing.into()), (2.0, 3.5)), "the arc side keeps its curve");
    assert_eq!(row_formula(doc(&s), id, closing, "X").as_deref(), Some("Geometry1.X1"));
    assert_eq!(flag(doc(&s), id, "NoFill"), 0.0);
    // An arc that is left drawing from the new first vertex takes its new chord.
    let mut s = blank_session();
    let id = triangle(&mut s);
    bend(&mut s, id, 2, (2.0, 0.5));
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 1}));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo", "LineTo"]);
    let got = corners(&mut s, id);
    assert!(near_p(got[0], (2.0, 2.0)) && near_p(got[1], (3.0, 1.0)), "{got:?}");
    let words = refused(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 2}));
    assert!(words.contains("a path needs two points"), "{words}");
}
