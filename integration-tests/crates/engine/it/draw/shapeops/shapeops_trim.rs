//! Trim: `shape.trim` through `Session::execute` as the control channel calls it. Each test is named for the vector or the rule
//! it holds to. Numbers are inches on a page of the default scale.
//!
//! **The order of the pieces** (SHAPEOPS-ORDER) is: the operands in the order they were named, and for each one its pieces **in path order from its start**.
//! A closed path that is cut anywhere is cut at its start too, so the piece before its first cut and the piece after its last are two. The vectors list pieces as
//! sets and fix no order, so the tests that name an order hold to this one.
//!
//! **Nothing is merged** (census ask 217, read as the reference does): a stretch that two paths run along stays once for each of them, in its own direction, and
//! each is cut at the ends of the others that lie on it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Value};
use kurbo::{PathSeg, Shape as _};
use serde_json::json;

use crate::draw::shapeops::shapeops::{
    Build, Pt, assert_near, assert_points, assert_unchanged, at, built, doc, error_of, flag_of, ids, line, local, near, num, pose_map, rect,
    row_types, section_count, session_with, top,
};
use crate::draw::shapeops::shapeops_cases::{Dir, cells_of, has_id, id_of, instance, text_of};
use crate::draw::shapeops::shapeops_join::{in_order_or_reverse, section_on_page};
use crate::{blank_session, run, snapshot};

fn red() -> Cell {
    Cell::constant(Value::from_text("#FF0000"))
}

fn blue() -> Cell {
    Cell::constant(Value::from_text("#0000FF"))
}

fn value_of(d: &Document, id: u32, name: &str) -> Option<String> {
    local(d, id, name).and_then(|(_, value)| value)
}

fn row_of(ix: u32, kind: &str, cells: &[(&str, f64)]) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, n) in cells {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN"));
    }
    Arc::new(row)
}

/// An ellipse in the box (`x0`, `y0`) to (`x1`, `y1`): one closed `Ellipse` row, which starts at its right end and runs anticlockwise.
pub(crate) fn ellipse(id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Build {
    let (w, h) = (x1 - x0, y1 - y0);
    let row = row_of(1, "Ellipse", &[("X", w / 2.0), ("Y", h / 2.0), ("A", w), ("B", h / 2.0), ("C", w / 2.0), ("D", h)]);
    Build::new(id, w, h).pin((x0 + x1) / 2.0, (y0 + y1) / 2.0).raw_section(vec![row], false)
}

/// Asserts that `got` is `want`, point for point and in its direction.
fn assert_path(what: &str, got: &[Pt], want: &[Pt]) {
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1));
    assert!(same, "{what}: got {got:?}, want {want:?} in this order");
}

/// The box of the shape's section `k` on the page.
fn page_box(d: &Document, id: u32, k: usize) -> kurbo::Rect {
    let mut path = built(d, id)[k].1.clone();
    path.apply_affine(pose_map(d, id));
    path.bounding_box()
}

/// A box within `tolerance` of the wanted one: the sides of a curve's box are as exact as the curve is, which is within 1E-4.
fn assert_box(what: &str, got: kurbo::Rect, want: (f64, f64, f64, f64), tolerance: f64) {
    let within = |a: f64, b: f64| (a - b).abs() <= tolerance;
    assert!(
        within(got.x0, want.0) && within(got.y0, want.1) && within(got.x1, want.2) && within(got.y1, want.3),
        "{what}: got ({}, {}) to ({}, {}), want ({}, {}) to ({}, {})",
        got.x0,
        got.y0,
        got.x1,
        got.y1,
        want.0,
        want.1,
        want.2,
        want.3
    );
}

// ----: a rectangle and a line --------------------------------------------------------------------------------------

#[test]
fn v18_a_line_across_a_rectangle_gives_six_open_pieces_with_the_rectangles_line_and_no_text() {
    let mut s = session_with(vec![
        rect(1, (0.0, 0.0, 4.0, 2.0)).cell("LineColor", red()).text("R").build(),
        line(2, (2.0, -1.0), (2.0, 3.0)).cell("LineColor", blue()).text("L").build(),
    ]);
    let result = run(&mut s, "shape.trim", json!({"ids": [1, 2]}));
    let made = ids(&result, "ids");
    assert_eq!(made.len(), 6, "{result}");
    assert_eq!(ids(&result, "deleted"), [1, 2]);
    let d = doc(&s);
    assert_eq!(top(d), made, "the originals are gone and the pieces are the last of the page, the last listed frontmost (SHAPEOPS-ORDER)");
    for id in &made {
        assert_eq!(section_count(d, *id), 1);
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 1.0, "every piece is open: NoFill 1");
        assert_eq!(value_of(d, *id, "LineColor").as_deref(), Some("#FF0000"), "the rectangle's line, the first shape's");
        assert_eq!(text_of(d, *id), None, "no text");
    }
    // From R, which is cut at its start too, then the line's three pieces, in path order from the start.
    assert_path("R, from its start", &section_on_page(d, made[0], 0), &[(0.0, 0.0), (2.0, 0.0)]);
    assert_points("R, right", &section_on_page(d, made[1], 0), &[(2.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0)]);
    assert_points("R, left and top", &section_on_page(d, made[2], 0), &[(2.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    assert!(in_order_or_reverse(&section_on_page(d, made[3], 0), &[(2.0, -1.0), (2.0, 0.0)]));
    assert!(in_order_or_reverse(&section_on_page(d, made[4], 0), &[(2.0, 0.0), (2.0, 2.0)]));
    assert!(in_order_or_reverse(&section_on_page(d, made[5], 0), &[(2.0, 2.0), (2.0, 3.0)]));
    // The middle piece of the line is a line that runs upwards: its length is its `Width`, its `Height` 0, its `Angle` 90 degrees.
    assert_near("Width of the middle piece", num(d, made[4], "Width"), 2.0);
    assert_near("Height of the middle piece", num(d, made[4], "Height"), 0.0);
    assert_near("Angle of the middle piece", num(d, made[4], "Angle"), std::f64::consts::FRAC_PI_2);
    for (name, want) in [("BeginX", 2.0), ("BeginY", 0.0), ("EndX", 2.0), ("EndY", 2.0)] {
        assert_near(name, num(d, made[4], name), want);
    }
}

#[test]
fn a_piece_of_several_segments_is_a_two_dimensional_shape_with_the_frame_of_its_own_box() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 4.0, 2.0)).build(), line(2, (2.0, -1.0), (2.0, 3.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    let d = doc(&s);
    // R's right piece: x 2 to 4, y 0 to 2, the second of R's three.
    for (cell, want) in
        [("Width", 2.0), ("Height", 2.0), ("PinX", 3.0), ("PinY", 1.0), ("LocPinX", 1.0), ("LocPinY", 1.0), ("Angle", 0.0), ("FlipX", 0.0)]
    {
        assert_near(cell, num(d, made[1], cell), want);
    }
    assert!(made.iter().all(|id| d.shape(&at(d, *id)).unwrap().kind == diacraft_doc::ShapeType::Shape));
}

// ---- V19: Learn's example -------------------------------------------------------------------------------------------------------

#[test]
fn v19_a_rectangle_and_an_oval_give_five_shapes() {
    let mut s = session_with(vec![rect(1, (1.0, 1.0, 4.0, 4.0)).build(), ellipse(2, (2.0, 2.0, 3.0, 6.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 5, "Fragment's regions would give three");
    let d = doc(&s);
    assert_path("the rectangle from its start", &section_on_page(d, made[0], 0), &[(1.0, 1.0), (4.0, 1.0), (4.0, 4.0), (3.0, 4.0)]);
    assert_path("its top between (3,4) and (2,4)", &section_on_page(d, made[1], 0), &[(3.0, 4.0), (2.0, 4.0)]);
    assert_path("and back to its start", &section_on_page(d, made[2], 0), &[(2.0, 4.0), (1.0, 4.0), (1.0, 1.0)]);
    // The oval starts where it is cut, so its two halves are each by their true extent: the upper through (2.5, 6), the lower through (2.5, 2).
    assert_box("the oval's upper half", page_box(d, made[3], 0), (2.0, 4.0, 3.0, 6.0), 1.0e-4);
    assert_box("its lower half", page_box(d, made[4], 0), (2.0, 2.0, 3.0, 4.0), 1.0e-4);
    for id in &made {
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 1.0);
    }
}

#[test]
fn the_pieces_of_a_curve_are_curves_that_lie_on_it() {
    // A circle of radius 1 about the origin, and a chord across it at y = 0.5.
    let mut s = session_with(vec![ellipse(1, (-1.0, -1.0, 1.0, 1.0)).build(), line(2, (-2.0, 0.5), (2.0, 0.5)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 6, "three arcs, the circle cut at its start too, and the line's three pieces");
    let d = doc(&s);
    let mut lengths = Vec::new();
    for id in &made[..3] {
        let mut path = built(d, *id)[0].1.clone();
        path.apply_affine(pose_map(d, *id));
        for seg in path.segments() {
            for k in 0..=10 {
                let p = kurbo::ParamCurve::eval(&seg, f64::from(k) / 10.0);
                assert!((p.to_vec2().hypot() - 1.0).abs() < 1.0e-4, "a point of an arc is on the circle: {p:?}");
            }
        }
        lengths.push(path.perimeter(1e-9));
    }
    // From the start at 0 degrees: 30 degrees, then the upper 120, then the rest of the way round, 210.
    for (length, degrees) in lengths.iter().zip([30.0_f64, 120.0, 210.0]) {
        assert!((length - degrees.to_radians()).abs() < 1.0e-3, "an arc of {degrees} degrees: {lengths:?}");
    }
}

// ----: no crossing ------------------------------------------------------------------------------------------------------

#[test]
fn v20_two_disjoint_squares_come_back_as_two_closed_shapes_with_the_first_shapes_formatting() {
    let mut s = session_with(vec![
        rect(1, (0.0, 0.0, 1.0, 1.0)).cell("LineColor", red()).build(),
        rect(2, (3.0, 0.0, 4.0, 1.0)).cell("LineColor", blue()).build(),
    ]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 2);
    let d = doc(&s);
    for (id, corners) in made.iter().zip([[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], [(3.0, 0.0), (4.0, 0.0), (4.0, 1.0), (3.0, 1.0)]]) {
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 0.0, "a closed path nothing crosses stays closed");
        assert_eq!(row_types(d, *id, 0), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
        assert_points("the square", &section_on_page(d, *id, 0), &corners);
        assert_eq!(value_of(d, *id, "LineColor").as_deref(), Some("#FF0000"), "both take the first shape's formatting");
    }
}

#[test]
fn an_open_path_that_nothing_crosses_comes_back_whole() {
    let mut s = session_with(vec![
        Build::new(1, 2.0, 1.0).pin(11.0, 10.5).section(&[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0)], false, true).build(),
        rect(2, (0.0, 0.0, 1.0, 1.0)).build(),
    ]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 2);
    let d = doc(&s);
    assert_eq!(row_types(d, made[0], 0), ["MoveTo", "LineTo", "LineTo"]);
    assert!(in_order_or_reverse(&section_on_page(d, made[0], 0), &[(10.0, 10.0), (11.0, 11.0), (12.0, 10.0)]));
    assert_eq!(flag_of(d, made[0], 0, "NoFill"), 1.0);
}

// ----: one shape, its own crossings --------------------------------------------------------------------------------------

#[test]
fn trim_takes_one_shape_and_cuts_it_where_it_crosses_itself() {
    // A bowtie: (0,0), (2,2), (2,0), (0,2), whose first and third edges cross at (1,1).
    let bowtie = Build::new(1, 2.0, 2.0).pin(1.0, 1.0).section(&[(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 2.0)], true, false).build();
    let mut s = session_with(vec![bowtie]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1]})), "ids");
    assert_eq!(made.len(), 3, "the right lobe, and the left one cut at its start too");
    let d = doc(&s);
    assert_path("from the start to the crossing", &section_on_page(d, made[0], 0), &[(0.0, 0.0), (1.0, 1.0)]);
    assert_points("the right lobe", &section_on_page(d, made[1], 0), &[(1.0, 1.0), (2.0, 2.0), (2.0, 0.0)]);
    assert_path("from the crossing back to the start", &section_on_page(d, made[2], 0), &[(1.0, 1.0), (0.0, 2.0), (0.0, 0.0)]);
    for id in &made {
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 1.0, "a piece that cutting made is open, though its ends meet");
    }
}

#[test]
fn a_closed_path_cut_in_one_place_is_cut_at_its_start_too() {
    // A line that ends on the bottom of the square at (1, 0): the square is cut there, and at its start.
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), line(2, (1.0, -1.0), (1.0, 0.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 3, "the square in two pieces, and the line");
    let d = doc(&s);
    assert_path("the square from its start", &section_on_page(d, made[0], 0), &[(0.0, 0.0), (1.0, 0.0)]);
    assert_path("from the cut round to the start", &section_on_page(d, made[1], 0), &[(1.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    assert!(made[..2].iter().all(|id| flag_of(d, *id, 0, "NoFill") == 1.0), "open: it was cut");
    assert!(in_order_or_reverse(&section_on_page(d, made[2], 0), &[(1.0, -1.0), (1.0, 0.0)]));
}

#[test]
fn a_closed_path_cut_at_its_start_alone_gives_one_open_piece_starting_and_ending_there() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), line(2, (-1.0, -1.0), (0.0, 0.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 2, "the square as one piece, and the line");
    let d = doc(&s);
    assert_points("the square", &section_on_page(d, made[0], 0), &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
    assert_eq!(flag_of(d, made[0], 0, "NoFill"), 1.0, "open: it was cut");
}

#[test]
fn a_path_is_cut_where_another_ends_on_it_and_not_where_two_ends_meet() {
    let mut s = session_with(vec![line(1, (0.0, 0.0), (4.0, 0.0)).build(), line(2, (2.0, 0.0), (2.0, 2.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 3, "the first line cut at (2,0), and the second whole");
    let d = doc(&s);
    assert!(in_order_or_reverse(&section_on_page(d, made[0], 0), &[(0.0, 0.0), (2.0, 0.0)]));
    assert!(in_order_or_reverse(&section_on_page(d, made[1], 0), &[(2.0, 0.0), (4.0, 0.0)]));
    assert!(in_order_or_reverse(&section_on_page(d, made[2], 0), &[(2.0, 0.0), (2.0, 2.0)]));
    // Two lines that meet end to end are already two stretches: nothing is cut.
    let mut s = session_with(vec![line(1, (0.0, 0.0), (1.0, 0.0)).build(), line(2, (1.0, 0.0), (2.0, 0.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 2);
}

#[test]
fn a_path_whose_end_is_within_the_closure_tolerance_of_another_touches_it_and_one_beyond_does_not() {
    // R35 with the tolerance: the end of the second line is 5E-6 above the first, which touches it; at 2E-5 it does not.
    for (gap, pieces) in [(0.000_005, 3), (0.000_02, 2)] {
        let mut s = session_with(vec![line(1, (0.0, 0.0), (4.0, 0.0)).build(), line(2, (2.0, gap), (2.0, 2.0)).build()]);
        let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
        assert_eq!(made.len(), pieces, "the end of the second line {gap} above the first");
    }
}

#[test]
fn two_squares_that_share_a_side_keep_it_once_each_in_its_own_direction() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), rect(2, (2.0, 0.0, 4.0, 2.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    let d = doc(&s);
    let want: [&[Pt]; 5] = [
        &[(0.0, 0.0), (2.0, 0.0)],
        &[(2.0, 0.0), (2.0, 2.0)],
        &[(2.0, 2.0), (0.0, 2.0), (0.0, 0.0)],
        &[(2.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0)],
        &[(2.0, 2.0), (2.0, 0.0)],
    ];
    assert_eq!(made.len(), want.len());
    for (id, points) in made.iter().zip(want) {
        assert_path("a piece", &section_on_page(d, *id, 0), points);
    }
}

/// The pieces of the lines from `a` to `b` of `lines`, in the order named, on the page.
fn trimmed_lines(lines: &[(Pt, Pt)]) -> Vec<Vec<Pt>> {
    let shapes = lines.iter().zip(1_u32..).map(|((from, to), id)| line(id, *from, *to).build()).collect();
    let mut s = session_with(shapes);
    let count = u32::try_from(lines.len()).unwrap();
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": (1..=count).collect::<Vec<_>>()})), "ids");
    assert!(made.iter().all(|id| *id > count), "new shapes: {made:?}");
    let d = doc(&s);
    made.iter().map(|id| section_on_page(d, *id, 0)).collect()
}

fn assert_lines(what: &str, lines: &[(Pt, Pt)], want: &[(Pt, Pt)]) {
    let got = trimmed_lines(lines);
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (one, (from, to)) in got.iter().zip(want) {
        assert_path(what, one, &[*from, *to]);
    }
}

#[test]
fn lines_that_lie_on_one_another_are_cut_at_each_others_ends_and_nothing_is_merged() {
    let at = |from: f64, to: f64| ((from, 5.0), (to, 5.0));
    assert_lines("a", &[at(1.0, 5.0), at(3.0, 7.0)], &[at(1.0, 3.0), at(3.0, 5.0), at(3.0, 5.0), at(5.0, 7.0)]);
    assert_lines("a, the second drawn right to left", &[at(1.0, 5.0), at(7.0, 3.0)], &[at(1.0, 3.0), at(3.0, 5.0), at(7.0, 5.0), at(5.0, 3.0)]);
    assert_lines("b", &[at(1.0, 7.0), at(3.0, 5.0)], &[at(1.0, 3.0), at(3.0, 5.0), at(5.0, 7.0), at(3.0, 5.0)]);
    assert_lines("c, two equal lines", &[at(1.0, 5.0), at(1.0, 5.0)], &[at(1.0, 5.0), at(1.0, 5.0)]);
    assert_lines("e, one line alone", &[at(1.0, 5.0)], &[at(1.0, 5.0)]);
    assert_lines(
        "three",
        &[at(0.0, 4.0), at(1.0, 5.0), at(2.0, 6.0)],
        &[at(0.0, 1.0), at(1.0, 2.0), at(2.0, 4.0), at(1.0, 2.0), at(2.0, 4.0), at(4.0, 5.0), at(2.0, 4.0), at(4.0, 5.0), at(5.0, 6.0)],
    );
    // A line across the stretch two share cuts both of them there.
    let across = ((2.0, 4.0), (2.0, 6.0));
    assert_lines(
        "crossed",
        &[at(1.0, 5.0), at(1.0, 5.0), across],
        &[at(1.0, 2.0), at(2.0, 5.0), at(1.0, 2.0), at(2.0, 5.0), ((2.0, 4.0), (2.0, 5.0)), ((2.0, 5.0), (2.0, 6.0))],
    );
}

#[test]
fn a_line_on_an_edge_of_a_rectangle_gives_the_stretch_twice_and_the_rectangle_is_cut_at_its_start() {
    // d: a rectangle 4 by 2 about (4,5) and a line on its upper edge. The rectangle runs anticlockwise from its lower left corner.
    let mut s = session_with(vec![rect(1, (2.0, 4.0, 6.0, 6.0)).build(), line(2, (3.0, 6.0), (5.0, 6.0)).build()]);
    let before = snapshot(&s);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    let d = doc(&s);
    let want: [&[Pt]; 4] = [
        &[(2.0, 4.0), (6.0, 4.0), (6.0, 6.0), (5.0, 6.0)],
        &[(5.0, 6.0), (3.0, 6.0)],
        &[(3.0, 6.0), (2.0, 6.0), (2.0, 4.0)],
        &[(3.0, 6.0), (5.0, 6.0)],
    ];
    assert_eq!(made.len(), want.len());
    for (id, points) in made.iter().zip(want) {
        assert_path("a piece", &section_on_page(d, *id, 0), points);
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 1.0);
    }
    for (id, (x, y, w, h)) in [(made[0], (4.0, 5.0, 4.0, 2.0)), (made[2], (2.5, 5.0, 1.0, 2.0))] {
        for (cell, size) in [("PinX", x), ("PinY", y), ("Width", w), ("Height", h)] {
            assert_near(cell, num(d, id, cell), size);
        }
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "one Undo brings the originals back");
}

#[test]
fn two_equal_rectangles_stay_two_closed_rectangles() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 4.0, 2.0)).build(), rect(2, (0.0, 0.0, 4.0, 2.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 2, "nothing cuts either");
    let d = doc(&s);
    for id in &made {
        assert_points("the rectangle", &section_on_page(d, *id, 0), &[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]);
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 0.0, "a closed path nothing cuts stays closed");
    }
}

/// A shape of one section: an arc from `from` to `to`, `bow` off its chord (positive: anticlockwise). Its local frame is the page's.
fn arc(id: u32, from: Pt, to: Pt, bow: f64) -> Build {
    let rows = vec![row_of(1, "MoveTo", &[("X", from.0), ("Y", from.1)]), row_of(2, "ArcTo", &[("X", to.0), ("Y", to.1), ("A", bow)])];
    Build::new(id, 1.0, 1.0).pin(0.5, 0.5).raw_section(rows, true)
}

/// Where the path of the piece `id` starts and ends, on the page.
fn ends_of_piece(d: &Document, id: u32) -> (Pt, Pt) {
    let mut path = built(d, id)[0].1.clone();
    path.apply_affine(pose_map(d, id));
    let segs: Vec<PathSeg> = path.segments().collect();
    let (first, last) = (kurbo::ParamCurve::start(&segs[0]), kurbo::ParamCurve::end(&segs[segs.len() - 1]));
    ((first.x, first.y), (last.x, last.y))
}

/// Asserts that the pieces `made` run from and to the points `want` in order.
fn assert_ends(d: &Document, made: &[u32], want: &[(Pt, Pt)]) {
    let close = |a: Pt, b: Pt| (a.0 - b.0).hypot(a.1 - b.1) < 1.0e-5;
    assert_eq!(made.len(), want.len(), "{made:?}");
    for (id, (from, to)) in made.iter().zip(want) {
        let (first, last) = ends_of_piece(d, *id);
        assert!(close(first, *from) && close(last, *to), "shape {id}: from {first:?} to {last:?}, want {from:?} to {to:?}");
    }
}

#[test]
fn two_arcs_of_one_circle_that_overlap_are_each_cut_at_the_others_end() {
    // The upper half from (1,0) to (-1,0) and the left half from (0,1) to (0,-1), of the circle of radius 1: they share the quarter from 90 to 180 degrees.
    let (east, north, west, south) = ((1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0));
    let mut s = session_with(vec![arc(1, east, west, 1.0).build(), arc(2, north, south, 1.0).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    let d = doc(&s);
    assert_ends(d, &made, &[(east, north), (north, west), (north, west), (west, south)]);
    for id in &made {
        let mut path = built(d, *id)[0].1.clone();
        path.apply_affine(pose_map(d, *id));
        assert!((path.perimeter(1.0e-9) - std::f64::consts::FRAC_PI_2).abs() < 1.0e-4, "a quarter of the circle");
    }
    // A line across the shared quarter at 135 degrees cuts both of them there.
    let mut s = session_with(vec![arc(1, east, west, 1.0).build(), arc(2, north, south, 1.0).build(), line(3, (0.0, 0.0), (-1.0, 1.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2, 3]})), "ids");
    assert_eq!(made.len(), 8, "three of each arc and the line in two");
}

#[test]
fn a_path_of_a_curve_and_a_line_that_crosses_back_over_it_is_cut_where_it_crosses() {
    // An arch from (0,0) to (2,0), and a line back from there to (0,1), which crosses the arch near (0.18, 0.91).
    let rows = vec![
        row_of(1, "MoveTo", &[("X", 0.0), ("Y", 0.0)]),
        row_of(2, "RelCubBezTo", &[("X", 2.0), ("Y", 0.0), ("A", 0.0), ("B", 2.0), ("C", 2.0), ("D", 2.0)]),
        row_of(3, "LineTo", &[("X", 0.0), ("Y", 1.0)]),
    ];
    let mut s = session_with(vec![Build::new(1, 1.0, 1.0).pin(0.5, 0.5).raw_section(rows, true).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1]})), "ids");
    assert_eq!(made.len(), 3, "to the crossing, the loop, and from it");
    let d = doc(&s);
    let crossing = ends_of_piece(d, made[0]).1;
    assert!((crossing.0 - 0.18).abs() < 0.01 && (crossing.1 - 0.91).abs() < 0.01, "{crossing:?}");
    assert_ends(d, &made, &[((0.0, 0.0), crossing), (crossing, crossing), (crossing, (0.0, 1.0))]);
}

#[test]
fn every_section_of_a_shape_is_a_path_of_its_own_and_the_hidden_ones_are_not_read() {
    // One shape with two crossing sections, and a hidden third that would cross them again.
    let two = Build::new(1, 2.0, 2.0)
        .pin(1.0, 1.0)
        .section(&[(0.0, 0.0), (2.0, 2.0)], false, true)
        .section(&[(0.0, 2.0), (2.0, 0.0)], false, true)
        .section(&[(0.0, 1.0), (2.0, 1.0)], false, true)
        .section_flag(2, "NoShow", true)
        .build();
    let mut s = session_with(vec![two]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1]})), "ids");
    assert_eq!(made.len(), 4, "each of the two lines cut at (1,1); the hidden one is not a path");
}

// ----: what is produced and what is refused -----------------------------------------------------------------

#[test]
fn trim_needs_a_shape_with_a_path_and_says_so_in_words_and_changes_nothing() {
    let mut s = session_with(vec![
        rect(1, (0.0, 0.0, 1.0, 1.0)).build(),
        Build::new(2, 1.0, 1.0).pin(5.0, 5.0).build(),
        line(3, (7.0, 7.0), (8.0, 8.0)).build(),
        line(4, (8.0, 8.0), (9.0, 7.0)).build(),
    ]);
    let _group = id_of(&run(&mut s, "shape.group", json!({"ids": [3, 4]})));
    let before = snapshot(&s);
    for (params, why) in [
        (json!({"ids": []}), "between 1 and 1000000 shape ids"),
        (json!({"ids": [2]}), "no geometry to draw"),
        (json!({"ids": [3, 1], "page": 1}), "share one container"),
    ] {
        let error = error_of(&mut s, "shape.trim", &params);
        assert!(error.to_string().contains(why), "{params}: {error}");
        assert!(error.to_string().contains("`shape.trim`"), "{error}");
        assert_unchanged(&s, &before, "a refused Trim");
    }
}

#[test]
fn a_shape_that_cannot_be_deleted_refuses_trim() {
    let mut s = session_with(vec![
        rect(1, (0.0, 0.0, 2.0, 2.0)).cell("LockDelete", Cell::constant(Value::from_text("1"))).build(),
        line(2, (1.0, -1.0), (1.0, 3.0)).build(),
    ]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.trim", &json!({"ids": [1, 2]}));
    assert!(error.to_string().contains("cannot be deleted"), "{error}");
    assert_unchanged(&s, &before, "a refused Trim");
}

#[test]
fn the_pieces_are_at_the_front_so_what_was_between_the_originals_is_behind_them() {
    let mut s =
        session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), rect(2, (8.0, 8.0, 9.0, 9.0)).build(), line(3, (1.0, -1.0), (1.0, 3.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 3]})), "ids");
    assert_eq!(made.len(), 6);
    let mut want = vec![2];
    want.extend(&made);
    assert_eq!(top(doc(&s)), want, "X then the pieces");
    assert!(made.iter().all(|id| *id > 3), "new ids, above every one on the page");
}

#[test]
fn a_turned_operand_takes_part_through_its_turn() {
    // A line 4 long turned 90 degrees about its middle (2, 1), so it runs from (2, -1) to (2, 3); it cuts the rectangle (0,0)-(4,2).
    let turned = Build::new(2, 4.0, 0.0).pin(2.0, 1.0).angle_degrees(90.0).section(&[(0.0, 0.0), (4.0, 0.0)], false, true).build();
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 4.0, 2.0)).build(), turned]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 6, "as V18");
    let d = doc(&s);
    // The two pieces of three segments are unturned boxes. The turned line's three pieces are lines, which run upwards.
    assert!([made[1], made[2]].iter().all(|id| near(num(d, *id, "Angle"), 0.0)), "the pieces with a box are unturned");
    for (id, from, to) in [(made[3], -1.0, 0.0), (made[4], 0.0, 2.0), (made[5], 2.0, 3.0)] {
        for (name, want) in [("BeginX", 2.0), ("BeginY", from), ("EndX", 2.0), ("EndY", to)] {
            assert_near(name, num(d, id, name), want);
        }
    }
}

// ----: glue and undo -----------------------------------------------------------------------------------------------

#[test]
fn a_connector_glued_to_an_original_keeps_its_end_unglued_and_undo_brings_everything_back_in_one_step() {
    let mut s = blank_session();
    let (a, b, d_) = (instance(&mut s, (1.0, 1.0, 3.0, 3.0)), instance(&mut s, (2.0, 2.0, 4.0, 4.0)), instance(&mut s, (7.0, 1.0, 8.0, 2.0)));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": d_}, "to": {"id": a, "point": 0}})));
    let end_before = (num(doc(&s), connector, "EndX"), num(doc(&s), connector, "EndY"));
    let before = snapshot(&s);
    let connects_to = |d: &Document, target: u32| d.page(1).unwrap().connects.iter().filter(|c| c.to_sheet == target).count();
    assert_eq!(connects_to(doc(&s), a), 1);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [a, b]})), "ids");
    assert!(made.len() >= 4, "the crossing squares are cut: {made:?}");
    let after = doc(&s);
    assert_eq!(connects_to(after, a), 0, "no Connect row for the end that was glued to the original");
    assert!(made.iter().all(|id| connects_to(after, *id) == 0), "the connector is glued to no piece");
    assert_eq!(connects_to(after, d_), 1, "its end at D is still glued");
    assert!(has_id(after, connector));
    assert_near("EndX", num(after, connector, "EndX"), end_before.0);
    assert_near("EndY", num(after, connector, "EndY"), end_before.1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "undo brings the originals back as they were");
    assert_eq!((snapshot(&s).undo_steps, snapshot(&s).redo_steps), (before.undo_steps, 1), "one step, now to redo");
    run(&mut s, "edit.redo", json!({}));
    assert!(made.iter().all(|id| has_id(doc(&s), *id)) && !has_id(doc(&s), a));
}

#[test]
fn the_step_is_named_for_the_operation_and_a_refused_trim_adds_none() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), line(2, (1.0, -1.0), (1.0, 3.0)).build()]);
    let before = snapshot(&s);
    let _ = error_of(&mut s, "shape.trim", &json!({"ids": [99]}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    run(&mut s, "shape.trim", json!({"ids": [1, 2]}));
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1);
    assert_eq!(after.next_undo.as_deref(), Some("Trim"));
}

// ----: inside a group ----------------------------------------------------------------------------------------------------

#[test]
fn shapes_picked_inside_a_group_give_pieces_that_are_the_groups_last_members_in_order() {
    let mut s =
        session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), line(2, (1.0, -1.0), (1.0, 3.0)).build(), rect(3, (8.0, 8.0, 9.0, 9.0)).build()]);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [1, 2, 3]})));
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 6);
    let d = doc(&s);
    let members: Vec<u32> = d.shape(&at(d, group)).unwrap().children.iter().map(|m| m.id).collect();
    let mut want = vec![3];
    want.extend(&made);
    assert_eq!(members, want, "C is unchanged and the pieces follow it, the last frontmost");
    assert_eq!(top(d), [group]);
}

// ---- the file and the far-out drawing -------------------------------------------------------------------------------------------

#[test]
fn the_pieces_save_to_vsdx_and_reopen_with_the_cells_equal() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 4.0, 2.0)).text("A").build(), line(2, (2.0, -1.0), (2.0, 3.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    let dir = Dir::new();
    let path = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut reopened = diacraft_engine::Session::isolated();
    run(&mut reopened, "file.open", json!({"path": path}));
    for id in made {
        assert_eq!(cells_of(doc(&s), id), cells_of(doc(&reopened), id), "shape {id}");
    }
}

#[test]
fn a_drawing_far_from_the_origin_is_cut_as_one_near_it() {
    let far = 1.0e8;
    let mut s =
        session_with(vec![rect(1, (far, far, far + 4.0, far + 2.0)).build(), line(2, (far + 2.0, far - 1.0), (far + 2.0, far + 3.0)).build()]);
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": [1, 2]})), "ids");
    assert_eq!(made.len(), 6);
    let d = doc(&s);
    assert_points(
        "R, right",
        &section_on_page(d, made[1], 0).iter().map(|p| (p.0 - far, p.1 - far)).collect::<Vec<Pt>>(),
        &[(2.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0)],
    );
}
