//! Fit Curve, Subtract and Trim on a shape whose kept frame has a side of no length (`docs/commands/draw.md`): a line with two ends whose frame has no
//! height or no width, as a file holds one, keeps the bends of its path, written along that side as plain lengths.
//!
//! **How a line is built.** Either frame a file has: the one that runs along the chord (`Width` its length, `Height` 0, `Angle` its direction), or the box between the ends
//! (`Width` `EndX-BeginX`, `Height` `EndY-BeginY`, `Angle` 0). The path is rows of plain lengths in that frame.

use diacraft_doc::{Cell, Document, Shape, Value};
use kurbo::{Affine, BezPath, ParamCurve, Point, Shape as _};
use serde_json::json;

use crate::draw::shapeops::shapeops::{Build, assert_near, at, built, doc, error_of, num, pose_map, rect, session_with};
use crate::draw::shapeops::shapeops_cases::{Dir, cells_of};
use crate::draw::shapeops::shapeops_fit::{drawn, stray_between};
use crate::{blank_session, run, snapshot};

/// The length of each line's chord.
const CHORD: f64 = 4.0;

/// A level, an upright and a slanted line: each its `ID`, where it begins and its chord's angle in degrees.
const DIRECTIONS: [(u32, (f64, f64), f64); 3] = [(1, (1.0, 5.0), 0.0), (2, (8.0, 1.0), 90.0), (3, (1.0, 1.0), 30.0)];

/// The bends of each line, as places along its chord and across it: an S that rises and falls unevenly, and ends where it began across.
fn bends() -> Vec<(f64, f64)> {
    (0..=24_u32)
        .map(|i| {
            let t = f64::from(i) / 24.0;
            (CHORD * t, 8.0 * t * (1.0 - t) * (t - 0.35))
        })
        .collect()
}

fn formula(source: &str, n: f64) -> Cell {
    Cell::with_formula(source, Some(Value::from_text(&format!("{n}")))).with_unit("IN")
}

fn value(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN")
}

fn ends(line: Build, begin: (f64, f64), end: (f64, f64)) -> Build {
    line.cell("BeginX", value(begin.0))
        .cell("BeginY", value(begin.1))
        .cell("EndX", value(end.0))
        .cell("EndY", value(end.1))
        .cell("PinX", formula("(BeginX+EndX)/2", f64::midpoint(begin.0, end.0)))
        .cell("PinY", formula("(BeginY+EndY)/2", f64::midpoint(begin.1, end.1)))
}

/// Where the end of a line that leaves `begin` at `degrees` is.
fn end_at(begin: (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    // A level and an upright line are exactly so: the noise of a cosine of ninety degrees is not a width.
    let tidy = |v: f64| if v.abs() < 1.0e-9 { 0.0 } else { v };
    (begin.0 + CHORD * tidy(cos), begin.1 + CHORD * tidy(sin))
}

/// A line whose frame runs along its chord, `Height` 0, its bends plain lengths.
fn along_the_chord(id: u32, begin: (f64, f64), degrees: f64) -> Shape {
    let end = end_at(begin, degrees);
    let line = ends(Build::new(id, CHORD, 0.0), begin, end)
        .cell("Width", formula("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", CHORD))
        .cell("LocPinX", formula("Width*0.5", CHORD / 2.0))
        .cell("LocPinY", formula("Height*0.5", 0.0))
        .cell("Angle", Cell::with_formula("ATAN2(EndY-BeginY,EndX-BeginX)", Some(Value::from_text(&format!("{}", degrees.to_radians())))));
    line.section(&bends(), false, true).build()
}

/// A line whose frame is the box between its ends, so that a level one has no height and an upright one no width; the bends turned by `degrees` as plain lengths in it.
fn between_the_ends(id: u32, begin: (f64, f64), degrees: f64) -> Shape {
    let end = end_at(begin, degrees);
    let (width, height) = (end.0 - begin.0, end.1 - begin.1);
    let turn = Affine::rotate(degrees.to_radians());
    let local: Vec<(f64, f64)> = bends()
        .iter()
        .map(|(u, v)| {
            let p = turn * Point::new(*u, *v);
            (p.x, p.y)
        })
        .collect();
    ends(Build::new(id, width, height), begin, end)
        .cell("Width", formula("EndX-BeginX", width))
        .cell("Height", formula("EndY-BeginY", height))
        .cell("LocPinX", formula("Width*0.5", width / 2.0))
        .cell("LocPinY", formula("Height*0.5", height / 2.0))
        .section(&local, false, true)
        .build()
}

/// The bends as a path in the chord's own frame.
fn bent_path() -> BezPath {
    let mut path = BezPath::new();
    for (i, (u, v)) in bends().into_iter().enumerate() {
        if i == 0 { path.move_to((u, v)) } else { path.line_to((u, v)) }
    }
    path
}

/// What the shape draws, brought back to the frame of its chord: its begin at the origin and its chord along x.
fn in_chord_frame(d: &Document, id: u32, begin: (f64, f64), degrees: f64) -> Vec<BezPath> {
    let back = Affine::rotate(-degrees.to_radians()) * Affine::translate((-begin.0, -begin.1));
    drawn(d, id)
        .into_iter()
        .map(|mut path| {
            path.apply_affine(back);
            path
        })
        .collect()
}

/// The two ways round between two paths.
fn apart(a: &[BezPath], b: &[BezPath]) -> f64 {
    stray_between(a, b).max(stray_between(b, a))
}

/// The cells of the rows of the shape's `Geometry` sections, those named `name`, as (formula, value).
fn row_cells(d: &Document, id: u32, name: &str) -> Vec<(Option<String>, Option<String>)> {
    let shape = d.shape(&at(d, id)).unwrap();
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry" && !s.del)
        .flat_map(|s| s.rows.iter())
        .filter_map(|r| r.cells.get(name))
        .map(|c| (c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned())))
        .collect()
}

fn row_count(d: &Document, id: u32) -> usize {
    row_cells(d, id, "X").len()
}

/// Fits the three lines of [`DIRECTIONS`] in one step and checks that each draws the level one's curve, turned, and the bends it had.
fn fits_all_three_alike(shapes: Vec<Shape>) -> diacraft_engine::Session {
    let mut s = session_with(shapes);
    let before = snapshot(&s);
    let result = run(&mut s, "shape.fit_curve", json!({"ids": [1, 2, 3], "tolerance": 0.01, "flags": 0}));
    assert_eq!(result["changed"], json!([1, 2, 3]), "{result}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one undo step");
    let d = doc(&s);
    let level = in_chord_frame(d, 1, DIRECTIONS[0].1, DIRECTIONS[0].2);
    for (id, begin, degrees) in DIRECTIONS {
        let got = in_chord_frame(d, id, begin, degrees);
        assert!(row_count(d, id) < 25, "shape {id}: {} rows", row_count(d, id));
        let off = apart(&got, &[bent_path()]);
        assert!(off <= 0.0101, "shape {id} is {off} from its bends");
        let turned = apart(&got, &level);
        assert!(turned <= 0.001, "shape {id} is {turned} from the level one, turned");
    }
    let after = snapshot(&s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one Undo gives the three back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, after.document);
    s
}

#[test]
fn a_level_an_upright_and_a_slanted_line_framed_along_their_chords_fit_to_the_same_curve_turned() {
    let s = fits_all_three_alike(DIRECTIONS.iter().map(|(id, begin, degrees)| along_the_chord(*id, *begin, *degrees)).collect());
    let d = doc(&s);
    for (id, ..) in DIRECTIONS {
        assert_near("the width", num(d, id, "Width"), CHORD);
        assert_near("the height stays none", num(d, id, "Height"), 0.0);
        // Across the chord there is nothing to be a share of: plain lengths. Along it, shares.
        assert!(row_cells(d, id, "Y").iter().all(|(formula, _)| formula.is_none()), "shape {id}: {:?}", row_cells(d, id, "Y"));
        assert!(row_cells(d, id, "X").iter().any(|(formula, _)| formula.as_deref().is_some_and(|f| f.starts_with("Width"))), "shape {id}");
    }
}

#[test]
fn a_level_an_upright_and_a_slanted_line_framed_between_their_ends_fit_to_the_same_curve_turned() {
    let s = fits_all_three_alike(DIRECTIONS.iter().map(|(id, begin, degrees)| between_the_ends(*id, *begin, *degrees)).collect());
    let d = doc(&s);
    let has = |id: u32, name: &str, of: &str| row_cells(d, id, name).iter().any(|(f, _)| f.as_deref().is_some_and(|f| f.starts_with(of)));
    let plain = |id: u32, name: &str| row_cells(d, id, name).iter().all(|(f, _)| f.is_none());
    assert!(has(1, "X", "Width") && plain(1, "Y"), "the level line: {:?}", row_cells(d, 1, "Y"));
    assert!(plain(2, "X") && has(2, "Y", "Height"), "the upright line: {:?}", row_cells(d, 2, "X"));
    assert!(has(3, "X", "Width") && has(3, "Y", "Height"), "the slanted line writes shares, as before");
}

#[test]
fn a_line_that_runs_down_from_its_begin_has_a_height_below_nothing_and_is_fitted_too() {
    let (begin, degrees) = ((1.0, 6.0), -30.0);
    let mut s = session_with(vec![between_the_ends(1, begin, degrees)]);
    assert!(num(doc(&s), 1, "Height") < -1.0);
    let result = run(&mut s, "shape.fit_curve", json!({"ids": [1], "tolerance": 0.01, "flags": 0}));
    assert_eq!(result["changed"], json!([1]), "{result}");
    let d = doc(&s);
    assert!(row_count(d, 1) < 25, "{}", row_count(d, 1));
    assert!(apart(&in_chord_frame(d, 1, begin, degrees), &[bent_path()]) <= 0.0101);
}

#[test]
fn the_bend_is_still_there_when_an_end_of_the_fitted_level_line_is_moved() {
    let begin = (1.0, 5.0);
    let mut s = session_with(vec![along_the_chord(1, begin, 0.0)]);
    run(&mut s, "shape.fit_curve", json!({"ids": [1], "tolerance": 0.01, "flags": 0}));
    let across = row_cells(doc(&s), 1, "Y");
    let fitted = in_chord_frame(doc(&s), 1, begin, 0.0);
    let height_of = |paths: &[BezPath]| {
        let rect = paths.iter().map(|p| p.bounding_box()).reduce(|a, b| a.union(b)).unwrap();
        (rect.y0, rect.y1)
    };
    let was = height_of(&fitted);
    assert!(was.1 > 0.5 && was.0 < -0.1, "it bends to both sides: {was:?}");
    run(&mut s, "connector.reconnect", json!({"id": 1, "end": "end", "target": {"x": 5.0, "y": 7.0}}));
    let d = doc(&s);
    assert_eq!(row_cells(d, 1, "Y"), across, "the places across are the lengths they were");
    let degrees = 2.0_f64.atan2(4.0).to_degrees();
    let moved = in_chord_frame(d, 1, begin, degrees);
    let now = height_of(&moved);
    assert!((now.0 - was.0).abs() < 1.0e-6 && (now.1 - was.1).abs() < 1.0e-6, "the bend is as deep: {was:?} then {now:?}");
    let ends = drawn(d, 1);
    let first = ends[0].segments().next().unwrap().eval(0.0);
    let last = ends[0].segments().last().unwrap().eval(1.0);
    assert!(first.distance(Point::new(1.0, 5.0)) < 1.0e-6, "{first:?}");
    assert!(last.distance(Point::new(5.0, 7.0)) < 1.0e-6, "the end is where it was put: {last:?}");
}

#[test]
fn a_fitted_level_line_saved_as_vsdx_opens_with_the_same_rows() {
    let mut s = session_with(vec![along_the_chord(1, (1.0, 5.0), 0.0), between_the_ends(2, (6.0, 1.0), 90.0)]);
    run(&mut s, "shape.fit_curve", json!({"ids": [1, 2], "tolerance": 0.01, "flags": 0}));
    let dir = Dir::new();
    let path = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut reopened = diacraft_engine::Session::isolated();
    run(&mut reopened, "file.open", json!({"path": path}));
    for id in [1, 2] {
        let rows = |d: &Document| cells_of(d, id).into_iter().filter(|cell| cell.0.starts_with("Geometry")).collect::<Vec<_>>();
        assert_eq!(rows(doc(&s)), rows(doc(&reopened)), "shape {id}");
        assert!(apart(&drawn(doc(&s), id), &drawn(doc(&reopened), id)) < 1.0e-6, "shape {id} draws the same");
    }
}

#[test]
fn a_line_of_one_place_is_refused_in_the_words_of_today() {
    // Neither width nor height: nothing to write the geometry in, however its rows bend.
    let shape = ends(Build::new(1, 0.0, 0.0), (2.0, 2.0), (2.0, 2.0)).section(&bends(), false, true).build();
    let mut s = session_with(vec![shape]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.fit_curve", &json!({"ids": [1], "tolerance": 0.01, "flags": 0}));
    assert!(error.to_string().contains("shape 1 has no width or no height to write the geometry in"), "{error}");
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
}

#[test]
fn a_level_line_drawn_with_the_freeform_tool_keeps_a_height_and_fit_curve_and_trim_take_it() {
    // A tool's line is framed along its chord, `Height` the extent across it: a level one that bends has a height, so neither command ever refused it.
    let mut s = blank_session();
    let made = run(&mut s, "shape.draw", json!({"page": 1, "tool": "freeform", "points": [[1, 5], [2, 5.7], [3, 4.6], [4, 5.4], [5, 5]]}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    assert!(num(doc(&s), id, "Height") > 0.3, "{made}");
    let old = drawn(doc(&s), id);
    run(&mut s, "shape.fit_curve", json!({"ids": [id], "tolerance": 0.05, "flags": 2}));
    assert!(apart(&drawn(doc(&s), id), &old) <= 0.0501);
    run(&mut s, "shape.trim", json!({"ids": [id]}));
}

#[test]
fn subtract_writes_a_side_of_no_length_of_a_kept_frame_as_plain_lengths() {
    // No width, and `LockCalcWH`: the frame stays. The rows are plain lengths, so the shape draws a rectangle of 4 by 2 about its pin; the second covers its left 3.
    let first = Build::new(1, 0.0, 2.0)
        .pin(2.0, 1.0)
        .cell("LockCalcWH", Cell::constant(Value::from_text("1")))
        .section(&[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)], true, false)
        .build();
    let mut s = session_with(vec![first, rect(2, (2.0, -1.0, 5.0, 3.0)).build()]);
    run(&mut s, "shape.subtract", json!({"ids": [1, 2]}));
    let d = doc(&s);
    assert_near("the width is kept", num(d, 1, "Width"), 0.0);
    assert_near("the height is kept", num(d, 1, "Height"), 2.0);
    let (_, mut stroke, _) = built(d, 1).remove(0);
    stroke.apply_affine(pose_map(d, 1));
    let rect = stroke.bounding_box();
    assert!((rect.x0 - 5.0).abs() < 1.0e-9 && (rect.x1 - 6.0).abs() < 1.0e-9, "what is left is beyond the second shape: {rect:?}");
    assert!((rect.y0).abs() < 1.0e-9 && (rect.y1 - 2.0).abs() < 1.0e-9, "{rect:?}");
    assert!(row_cells(d, 1, "X").iter().all(|(f, _)| f.is_none()), "{:?}", row_cells(d, 1, "X"));
    assert!(row_cells(d, 1, "Y").iter().any(|(f, _)| f.as_deref().is_some_and(|f| f.starts_with("Height"))), "{:?}", row_cells(d, 1, "Y"));
}
