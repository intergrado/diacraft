//! What the Arc and Pencil tools write for a curve: one `EllipticalArcTo` row. The Arc's is a quarter of the ellipse whose half-axes are the sides of the drag, level on the page:
//! a quarter of a circle for equal sides, and an arc of no height for a level or an upright drag. The Pencil's has equal axes on the fitted circle.
//! Everything that reads the arc of a circle reads it as it reads the `ArcTo` row of the same bow. Lengths are paper inches on a page of the default scale.

use diacraft_doc::Document;
use diacraft_engine::draw::Pose;
use diacraft_engine::snap::{Query, SnapPage, SnapSettings, Snapped, Strength, Subject, Use, snap};
use diacraft_engine::{EngineError, Session, draw::pen::is_drawn_line};
use diacraft_geom::kurbo::{Point, Size, Vec2};
use diacraft_geom::{CircularArc, EllipseArc, circular_arc, elliptical_arc};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_picture::readback;
use crate::draw::pen::draw_tools::{kinds, near_p, num_of, num0, on_page, rows, shape_of};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

/// The middle of a quarter of a circle stands this share of its chord from the chord: `tan(22.5 degrees) / 2`.
const ARC_BOW: f64 = 0.207_106_781_186_547_5;

/// The points of a sampled outline.
const SAMPLES: u32 = 20;

/// The rows of each shape that is an arc, by shape id and row.
const ARC_ROWS: [(u32, usize); 4] = [(1, 2), (2, 3), (2, 5), (3, 2)];

fn draw(s: &mut Session, tool: &str, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

fn point(p: (f64, f64)) -> Point {
    Point::new(p.0, p.1)
}

pub(crate) fn pose_of(d: &Document, id: u32) -> Pose {
    Pose {
        pin: (num_of(d, id, "PinX"), num_of(d, id, "PinY")),
        loc: (num_of(d, id, "LocPinX"), num_of(d, id, "LocPinY")),
        angle: num0(d, id, "Angle"),
        flip_x: num0(d, id, "FlipX") != 0.0,
        flip_y: num0(d, id, "FlipY") != 0.0,
    }
}

/// The points `was`, drawn in the frame `before` of a shape that is not flipped, as a stretch of the frame's width by `factor` leaves them in the frame `after`.
pub(crate) fn stretched_image(was: &[(f64, f64)], before: &Pose, after: &Pose, factor: f64) -> Vec<(f64, f64)> {
    let (sin, cos) = before.angle.sin_cos();
    was.iter()
        .map(|p| {
            let (dx, dy) = (p.0 - before.pin.0, p.1 - before.pin.1);
            after.up(((dx * cos + dy * sin + before.loc.0) * factor, -dx * sin + dy * cos + before.loc.1))
        })
        .collect()
}

fn on_circle(arc: &CircularArc, u: f64) -> (f64, f64) {
    let t = arc.start_angle + arc.sweep * u;
    (arc.center.x + arc.radius * t.cos(), arc.center.y + arc.radius * t.sin())
}

fn on_ellipse(arc: &EllipseArc, u: f64) -> (f64, f64) {
    let t = arc.start_angle + arc.sweep * u;
    let (sin, cos) = arc.rotation.sin_cos();
    let p = arc.center + Vec2::new(cos, sin) * (arc.radii.x * t.cos()) + Vec2::new(-sin, cos) * (arc.radii.y * t.sin());
    (p.x, p.y)
}

/// Twenty points of the circle's arc from `a` to `b` that bows `bow` to the right of the way from `a` to `b`: the arc an `ArcTo` row draws.
fn circle_points(a: (f64, f64), b: (f64, f64), bow: f64) -> Vec<(f64, f64)> {
    let arc = circular_arc(point(a), point(b), bow, Size::new(1.0, 1.0)).expect("an arc");
    (0..SAMPLES).map(|k| on_circle(&arc, f64::from(k) / f64::from(SAMPLES - 1))).collect()
}

/// Twenty points of the Arc tool's curve from `a` to `b`, neither level nor upright: the quarter of the ellipse whose half-axes are the sides of the drag, its centre the corner of
/// the drag's box to the right of the way from `a` to `b`.
fn quarter_points(a: (f64, f64), b: (f64, f64)) -> Vec<(f64, f64)> {
    let centre = if (b.0 - a.0) * (b.1 - a.1) > 0.0 { (b.0, a.1) } else { (a.0, b.1) };
    (0..SAMPLES)
        .map(|k| {
            let (sin, cos) = (std::f64::consts::FRAC_PI_2 * f64::from(k) / f64::from(SAMPLES - 1)).sin_cos();
            (centre.0 + (a.0 - centre.0) * cos + (b.0 - centre.0) * sin, centre.1 + (a.1 - centre.1) * cos + (b.1 - centre.1) * sin)
        })
        .collect()
}

/// A Pencil stroke along the quarter circle from `a` to `b` that bows to the left of the way it goes: the arc of a circle on a level or an upright chord, which the Arc tool draws
/// straight.
pub(crate) fn quarter_stroke(a: [f64; 2], b: [f64; 2]) -> Vec<[f64; 2]> {
    // The circle's centre stands half the chord to the right of the chord's middle.
    let centre = ((a[0] + b[0]) / 2.0 + (b[1] - a[1]) / 2.0, (a[1] + b[1]) / 2.0 - (b[0] - a[0]) / 2.0);
    let radius = (a[0] - centre.0).hypot(a[1] - centre.1);
    let from = (a[1] - centre.1).atan2(a[0] - centre.0);
    let mut stroke: Vec<[f64; 2]> = (0..=20)
        .map(|k| {
            let (sin, cos) = (from - std::f64::consts::FRAC_PI_2 * f64::from(k) / 20.0).sin_cos();
            [centre.0 + radius * cos, centre.1 + radius * sin]
        })
        .collect();
    if let Some(first) = stroke.first_mut() {
        *first = a;
    }
    if let Some(last) = stroke.last_mut() {
        *last = b;
    }
    stroke
}

/// Twenty points, on the page, of the arc that row `n` (from 1) of shape `id` draws: an `EllipticalArcTo`, from the vertex of the row before.
pub(crate) fn drawn_points(d: &Document, id: u32, n: usize) -> Vec<(f64, f64)> {
    let all = rows(d, id);
    let (before, row) = (&all[n - 2].1, &all[n - 1]);
    assert_eq!(row.0, "EllipticalArcTo", "row {n}: {all:?}");
    let cells = &row.1;
    let arc =
        elliptical_arc(point((before["X"], before["Y"])), point((cells["A"], cells["B"])), point((cells["X"], cells["Y"])), cells["C"], cells["D"])
            .expect("an elliptical arc");
    let pose = pose_of(d, id);
    (0..SAMPLES).map(|k| pose.up(on_ellipse(&arc, f64::from(k) / f64::from(SAMPLES - 1)))).collect()
}

pub(crate) fn assert_points(got: &[(f64, f64)], want: &[(f64, f64)], within: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (n, (a, b)) in got.iter().zip(want).enumerate() {
        assert!((a.0 - b.0).hypot(a.1 - b.1) <= within, "{what}: point {n} is {a:?} for {b:?}");
    }
}

/// The formula of a cell of row `row` (its `IX`) of the first `Geometry` section, as the shape holds it itself; `None` for a value.
fn formula(d: &Document, id: u32, row: u32, cell: &str) -> Option<String> {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let found = section.rows.iter().find(|r| r.ix == Some(row))?;
    found.cells.get(&diacraft_doc::CellName::new(cell))?.formula.text().map(str::to_owned)
}

/// Writes row `row` of shape `id` as a shape from a file may hold it: an `ArcTo` of bow `bow`, at the same vertex.
pub(crate) fn as_arc_to(s: &mut Session, id: u32, row: u32, bow: f64) {
    let (x, y) = {
        let d = doc(s);
        (formula(d, id, row, "X").expect("X"), formula(d, id, row, "Y").expect("Y"))
    };
    run(s, "sheet.delete_row", json!({"id": id, "section": "Geometry1", "row": row}));
    run(s, "sheet.add_row", json!({"id": id, "section": "Geometry1", "type": "ArcTo", "after": row - 1}));
    for (cell, formula) in [("X", x), ("Y", y), ("A", format!("{bow} in"))] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": format!("Geometry1.{cell}{row}"), "formula": formula}));
    }
    assert_eq!(kinds(doc(s), id)[usize::try_from(row).unwrap() - 1], "ArcTo");
}

/// The bow of the Arc tool's arc from `a` to `b`: to the left of the way the pointer went.
pub(crate) fn tool_bow(a: (f64, f64), b: (f64, f64)) -> f64 {
    -ARC_BOW * (b.0 - a.0).hypot(b.1 - a.1)
}

/// A stroke of the Pencil with two corners and two bends: a line to the right, an arc up that bulges right (bow 0.3), a line to the left, and an arc down that bulges left (bow
/// 0.25). Each point lies on its line or circle, and no two are less than a tenth of an inch apart, so that the fit ends each piece at its corner.
fn two_bends() -> Vec<(f64, f64)> {
    let mut stroke = vec![(1.0, 1.0), (2.0, 1.0), (3.0, 1.0)];
    let first = circular_arc(point((3.0, 1.0)), point((3.0, 3.0)), 0.3, Size::new(1.0, 1.0)).unwrap();
    stroke.extend((1..20).map(|k| on_circle(&first, f64::from(k) / 20.0)));
    stroke.extend([(3.0, 3.0), (2.0, 3.0), (1.0, 3.0)]);
    let second = circular_arc(point((1.0, 3.0)), point((1.0, 1.5)), 0.25, Size::new(1.0, 1.0)).unwrap();
    stroke.extend((1..16).map(|k| on_circle(&second, f64::from(k) / 16.0)));
    stroke.push((1.0, 1.5));
    stroke
}

/// The two bends drawn as four strokes of the Pencil, each going on from the last: a line, a bend, a line and a bend (one stroke is one segment).
fn draw_two_bends(s: &mut Session) -> u32 {
    let stroke = two_bends();
    let id = draw(s, "pencil", json!(stroke[..3]));
    for piece in [&stroke[2..23], &stroke[22..25], &stroke[24..]] {
        run(s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": piece, "continue": id}));
    }
    id
}

/// A stroke along the circle through (1, 4), (2, 4.5) and (3, 4): one arc, a 1-D shape.
fn one_bend() -> Vec<(f64, f64)> {
    let arc = circular_arc(point((1.0, 4.0)), point((3.0, 4.0)), -0.5, Size::new(1.0, 1.0)).unwrap();
    let mut stroke: Vec<(f64, f64)> = (0..=20).map(|k| on_circle(&arc, f64::from(k) / 20.0)).collect();
    if let Some(last) = stroke.last_mut() {
        *last = (3.0, 4.0);
    }
    stroke
}

#[test]
fn an_arc_drawn_from_two_two_to_four_three_is_a_quarter_of_the_ellipse_of_its_drag() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[2, 2], [4, 3]]));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo"]);
    let row = &rows(d, id)[1].1;
    // The six cells: the end, the point half-way round, the level of the page in the turned frame and the width over the height.
    assert_eq!(row.keys().map(String::as_str).collect::<Vec<_>>(), ["A", "B", "C", "D", "X", "Y"]);
    assert_eq!(["X", "Y", "B"].map(|c| formula(d, id, 2, c)), ["Width*1", "Height*0", "Height*1"].map(|f| Some(f.to_owned())));
    assert!(formula(d, id, 2, "C").is_some_and(|f| f.starts_with("_ELLIPSE_THETA(")));
    assert!(formula(d, id, 2, "D").is_some_and(|f| f.starts_with("_ELLIPSE_ECC(")));
    assert!(formula(d, id, 2, "A").is_some_and(|f| f.starts_with("Width*0.37573593128")), "{:?}", formula(d, id, 2, "A"));
    let (length, root) = (5.0_f64.sqrt(), std::f64::consts::SQRT_2 - 1.0);
    let (a, b) = (length / 2.0 - root * 3.0 / (2.0 * length), root * 2.0 / length);
    for (cell, want) in [("X", length), ("Y", 0.0), ("A", a), ("B", b), ("C", -0.5_f64.atan()), ("D", 2.0)] {
        assert!((row[cell] - want).abs() < 1.0e-9, "{cell}: {} for {want}", row[cell]);
    }
    assert_points(&drawn_points(d, id, 2), &quarter_points((2.0, 2.0), (4.0, 3.0)), 1.0e-9, "slanted");
    assert!(is_drawn_line(d, 1, id), "one segment keeps its one-dimensional frame");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drag_of_two_by_one_and_an_upright_drag_write_c_level_with_the_page() {
    let mut s = blank_session();
    let slanted = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    let upright = draw(&mut s, "arc", json!([[4, 5], [4, 7]]));
    let d = doc(&s);
    // Two wide and one high: the frame is turned by 0.4636 and the ellipse lies level on the page, so `C` is -0.4636 and `D` 2.
    assert!((num_of(d, slanted, "Width") - 2.236_068).abs() < 1.0e-6 && (num_of(d, slanted, "Angle") - 0.463_648).abs() < 1.0e-6);
    let row = &rows(d, slanted)[1].1;
    assert!((row["C"] + 0.463_648).abs() < 1.0e-6 && (row["D"] - 2.0).abs() < 1.0e-9, "{row:?}");
    // Straight up: an arc of no height, `C` -90 degrees, `D` 1 and `B` 0.
    assert_eq!(kinds(d, upright), ["MoveTo", "EllipticalArcTo"]);
    let row = &rows(d, upright)[1].1;
    assert!((row["C"] + std::f64::consts::FRAC_PI_2).abs() < 1.0e-9 && row["D"] == 1.0 && row["B"] == 0.0, "{row:?}");
    assert_eq!(num_of(d, upright, "Height"), 0.0);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_level_drag_an_upright_one_and_one_to_the_left_make_an_arc_of_no_height() {
    let drags = [((1.0, 2.0), (5.0, 2.0), false), ((2.0, 1.0), (2.0, 4.0), false), ((5.0, 2.0), (1.0, 2.0), false), ((1.0, 1.0), (5.0, 1.0), true)];
    for (a, b, shift) in drags {
        let mut s = blank_session();
        let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [a, b], "shift": shift})));
        let d = doc(&s);
        assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo"], "{a:?} to {b:?}");
        assert_eq!(
            ["X", "Y", "A", "B"].map(|c| formula(d, id, 2, c)),
            [Some("Width*1"), None, Some("Width*0.5"), None].map(|f| f.map(str::to_owned)),
            "{a:?} to {b:?}"
        );
        let row = &rows(d, id)[1].1;
        // Shift does nothing with the Arc.
        let end = b;
        // `C` keeps the level of the page: along it or against it, the same axis. The direction is the drag's, as the `Angle` cell holds nine places of it.
        let along = f64::atan2(end.1 - a.1, end.0 - a.0);
        assert!((row["C"] + along).sin().abs() < 1.0e-12 && row["D"] == 1.0 && row["B"] == 0.0, "{a:?} to {b:?}: {row:?}");
        assert_eq!(num_of(d, id, "Height"), 0.0);
        assert_points(&on_page(d, id), &[a, end], 1.0e-6, "straight");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn pencil_strokes_of_two_bends_write_line_and_elliptical_arc_rows_on_the_fitted_circles() {
    let mut s = blank_session();
    let id = draw_two_bends(&mut s);
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo"]);
    assert_points(&drawn_points(d, id, 3), &circle_points((3.0, 1.0), (3.0, 3.0), 0.3), 1.0e-9, "the bend up");
    assert_points(&drawn_points(d, id, 5), &circle_points((1.0, 3.0), (1.0, 1.5), 0.25), 1.0e-9, "the bend down");
    for row in [3, 5] {
        let cells = &rows(d, id)[row - 1].1;
        assert!(cells["C"].abs() < 1.0e-12 && (cells["D"] - 1.0).abs() < 1.0e-12, "row {row}: {cells:?}");
        for (cell, of) in [("A", "Width*"), ("B", "Height*")] {
            assert!(formula(d, id, u32::try_from(row).unwrap(), cell).is_some_and(|f| f.starts_with(of)), "row {row} {cell} is a share of the box");
        }
    }
    // One stroke of one bend is a one-dimensional shape with the same row.
    let single = draw(&mut s, "pencil", json!(one_bend()));
    let d = doc(&s);
    assert_eq!(kinds(d, single), ["MoveTo", "EllipticalArcTo"]);
    assert_points(&drawn_points(d, single, 2), &circle_points((1.0, 4.0), (3.0, 4.0), -0.5), 1.0e-9, "one bend");
    // Its control point is the arc's middle: half of `Width`, all of `Height`.
    assert_eq!(["A", "B"].map(|c| formula(d, single, 2, c)), ["Width*0.5", "Height*1"].map(|f| Some(f.to_owned())));
    assert!(is_drawn_line(d, 1, single));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_arc_on_a_page_of_another_scale_is_written_in_its_drawing_units() {
    use diacraft_doc::{CellAddr, CellEdit, SheetRef, Value, WriteOrigin};
    let mut s = blank_session();
    // Two drawing units to a paper inch.
    s.edit("scale", |d| {
        d.write_cell(&SheetRef::Page(1), &CellAddr::direct("DrawingScale"), CellEdit::Value(Value::from_text("2")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    let id = draw(&mut s, "arc", json!([[2, 2], [4, 3]]));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo"]);
    let row = &rows(d, id)[1].1;
    let (length, root) = (5.0_f64.sqrt(), std::f64::consts::SQRT_2 - 1.0);
    // Twice the paper inches: the lengths double, `C` and `D` stay.
    let (a, b) = (2.0 * (length / 2.0 - root * 3.0 / (2.0 * length)), 4.0 * root / length);
    assert!((row["A"] - a).abs() < 1.0e-9 && (row["B"] - b).abs() < 1.0e-9, "{row:?}");
    assert!((row["C"] + 0.5_f64.atan()).abs() < 1.0e-9 && (row["D"] - 2.0).abs() < 1.0e-9, "{row:?}");
}

#[test]
fn an_arc_goes_on_from_either_end_of_a_turned_line_as_an_elliptical_arc() {
    let mut s = blank_session();
    let id = draw(&mut s, "line", json!([[2, 2], [4, 2]]));
    run(&mut s, "shape.rotate", json!({"ids": [id], "by": 30}));
    let ends = on_page(doc(&s), id);
    let (start, end) = (ends[0], *ends.last().unwrap());
    let beyond = (end.0 + 1.0, end.1 + 2.0);
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [end, beyond], "continue": id}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "EllipticalArcTo"]);
    assert_points(&drawn_points(d, id, 3), &quarter_points(end, beyond), 1.0e-6, "from the end");
    // Level on the page, in a frame turned by 30 degrees: the calls name the longer axis, which stands upright on the page and is twice the other.
    let row = &rows(d, id)[2].1;
    assert!((row["C"] + 2.0 * std::f64::consts::FRAC_PI_3).abs() < 1.0e-9 && (row["D"] - 2.0).abs() < 1.0e-9, "{row:?}");
    let back = (start.0 - 1.0, start.1 - 1.0);
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [start, back], "continue": id, "vertex": "start"}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo"]);
    // Drawn out from the start, the path comes in to it along the arc.
    let mut want = circle_points(start, back, tool_bow(start, back));
    want.reverse();
    assert_points(&drawn_points(d, id, 2), &want, 1.0e-6, "from the start");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_vertex_listing_gives_the_arcs_middle_mark_on_the_arc_and_its_eccentricity_handles() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[2, 2], [4, 3]]));
    let listing = run(&mut s, "shape.vertices", json!({"id": id}));
    let row = &listing["sections"][0]["rows"][1];
    assert_eq!(row["kind"], "EllipticalArcTo", "{listing}");
    let at = |p: &Json| (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap());
    // The ellipse of the drag: its centre (4, 2), its half-axes 2 along the page and 1 up it.
    let half = std::f64::consts::FRAC_1_SQRT_2;
    assert!(near_p(at(&row["control"]), (4.0 - 2.0 * half, 2.0 + half)), "the middle mark lies on the arc: {listing}");
    let ellipse = &row["ellipse"];
    assert!(near_p(at(&ellipse["centre"]), (4.0, 2.0)), "{listing}");
    let (major, minor) = (at(&ellipse["major"]), at(&ellipse["minor"]));
    assert!(((major.0 - 4.0).abs() - 2.0).abs() < 1.0e-6 && (major.1 - 2.0).abs() < 1.0e-6, "the major handle: {listing}");
    assert!((minor.0 - 4.0).abs() < 1.0e-6 && ((minor.1 - 2.0).abs() - 1.0).abs() < 1.0e-6, "the minor handle: {listing}");
    // Edit Points takes the eccentricity of the drawn arc.
    run(&mut s, "shape.arc_eccentricity", json!({"id": id, "section": 0, "row": 2, "angle": 0, "ratio": 3}));
    assert!((rows(doc(&s), id)[1].1["D"] - 3.0).abs() < 1.0e-9);
}

/// How far `p` is from each end of an arc: with the side of the chord it is on, that says where it is on the curve.
fn from_ends(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let (a, b) = (points[0], *points.last().unwrap());
    points.iter().map(|p| ((p.0 - a.0).hypot(p.1 - a.1), (p.0 - b.0).hypot(p.1 - b.1))).collect()
}

/// Whether the middle of the arc is to the left of the way from its start to its end.
fn to_the_left(points: &[(f64, f64)]) -> bool {
    let (a, b, m) = (points[0], *points.last().unwrap(), points[points.len() / 2]);
    (b.0 - a.0) * (m.1 - a.1) - (b.1 - a.1) * (m.0 - a.0) > 0.0
}

#[test]
fn a_drawn_arc_keeps_its_curve_when_it_is_turned_flipped_and_stretched() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[2, 2], [4, 3]]));
    let was = drawn_points(doc(&s), id, 2);
    let (shape, side) = (from_ends(&was), to_the_left(&was));
    for (command, params, mirrored) in [
        ("shape.rotate", json!({"ids": [id], "by": 30}), false),
        ("shape.flip", json!({"ids": [id], "axis": "horizontal"}), true),
        ("shape.flip", json!({"ids": [id], "axis": "vertical"}), true),
    ] {
        run(&mut s, command, params.clone());
        let moved = drawn_points(doc(&s), id, 2);
        for (a, b) in from_ends(&moved).iter().zip(&shape) {
            assert!((a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9, "{command} {params}: {a:?} for {b:?}");
        }
        assert_eq!(to_the_left(&moved), side != mirrored, "{command} {params}");
        run(&mut s, "edit.undo", json!({}));
    }
    // The end moved (a resize of a line's chord). `C` and `D` are calls of the width and the height, so the arc stays the stretched image of the arc that was drawn.
    let other = draw(&mut s, "arc", json!([[2, 5], [4, 7]]));
    let (was, before) = (drawn_points(doc(&s), other, 2), pose_of(doc(&s), other));
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "EndX", "formula": "7 in"}));
    let want = stretched_image(&was, &before, &pose_of(doc(&s), other), (29.0_f64 / 8.0).sqrt());
    assert_points(&drawn_points(doc(&s), other, 2), &want, 1.0e-8, "stretched");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_pencil_shape_of_two_bends_made_twice_as_big_draws_each_bend_twice_as_big() {
    let mut s = blank_session();
    let id = draw_two_bends(&mut s);
    let d = doc(&s);
    let (x0, y0) = (num_of(d, id, "PinX") - num_of(d, id, "Width") / 2.0, num_of(d, id, "PinY") - num_of(d, id, "Height") / 2.0);
    let (width, height) = (num_of(d, id, "Width"), num_of(d, id, "Height"));
    let was = [drawn_points(d, id, 3), drawn_points(d, id, 5)];
    run(&mut s, "shape.resize", json!({"id": id, "x": x0, "y": y0, "width": width * 2.0, "height": height * 2.0}));
    let d = doc(&s);
    for (row, was) in [3, 5].into_iter().zip(was) {
        let want: Vec<(f64, f64)> = was.iter().map(|p| (x0 + (p.0 - x0) * 2.0, y0 + (p.1 - y0) * 2.0)).collect();
        assert_points(&drawn_points(d, id, row), &want, 1.0e-6, "twice as big");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A drawing of the Arc tool's arc of equal sides, a quarter of a circle, and of the Pencil's two bends.
fn arc_and_bends() -> Session {
    let mut s = blank_session();
    draw(&mut s, "arc", json!([[5, 1], [7, 3]]));
    draw_two_bends(&mut s);
    draw(&mut s, "pencil", json!(one_bend()));
    s
}

/// [`arc_and_bends`] with a slanted arc of the Arc tool beside them, whose `C` and `D` a save keeps.
fn with_a_slanted_arc() -> Session {
    let mut s = arc_and_bends();
    draw(&mut s, "arc", json!([[1, 6], [3, 7]]));
    s
}

#[test]
fn drawn_arcs_save_and_open_again_in_diacraft_vsdx_and_odg_as_they_were() {
    let want = with_a_slanted_arc();
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut saving = with_a_slanted_arc();
        let path = dir.path(&format!("arcs.{ext}"));
        run(&mut saving, "file.save_as", json!({"path": path}));
        let again = opened(&path);
        for (id, row) in ARC_ROWS.into_iter().chain([(4, 2)]) {
            assert_eq!(kinds(doc(&again), id), kinds(doc(&want), id), "{ext}: shape {id}");
            assert_points(&drawn_points(doc(&again), id, row), &drawn_points(doc(&want), id, row), 1.0e-6, ext);
            for cell in ["C", "D"] {
                assert!((rows(doc(&again), id)[row - 1].1[cell] - rows(doc(&want), id)[row - 1].1[cell]).abs() < 1.0e-9, "{ext}: {cell}");
            }
        }
        assert_eq!(check_session(&again), Ok(()), "{ext}");
    }
}

/// The premise of the comparisons: what the tools draw holds elliptical arcs, where the other drawing holds `ArcTo` rows.
fn assert_elliptical(s: &Session) {
    for (id, row) in ARC_ROWS {
        assert_eq!(kinds(doc(s), id)[row - 1], "EllipticalArcTo", "shape {id}, row {row}");
    }
}

/// The same drawing with every arc row written as an `ArcTo`. The bows are those the tools make, to the right of the way the path goes.
fn with_arc_to_rows(mut s: Session) -> Session {
    as_arc_to(&mut s, 1, 2, tool_bow((5.0, 1.0), (7.0, 3.0)));
    as_arc_to(&mut s, 2, 3, 0.3);
    as_arc_to(&mut s, 2, 5, 0.25);
    as_arc_to(&mut s, 3, 2, -0.5);
    s
}

/// The numbers of a text, in order, a sign and a decimal part and an exponent included.
fn numbers(text: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut digits = String::new();
    for c in text.chars().chain([' ']) {
        let starts = c.is_ascii_digit() || c == '.';
        if starts || (matches!(c, 'e' | 'E') && !digits.is_empty()) || (matches!(c, '-' | '+') && digits.ends_with(['e', 'E'])) {
            digits.push(c);
        } else {
            if let Ok(n) = digits.parse() {
                out.push(n);
            }
            digits.clear();
            if c == '-' {
                digits.push(c);
            }
        }
    }
    out
}

/// The numbers of the attributes `name="..."` of a file, in order.
fn attribute_numbers(file: &str, name: &str) -> Vec<f64> {
    file.split(&format!(" {name}=\"")).skip(1).flat_map(|rest| numbers(rest.split('"').next().unwrap_or_default())).collect()
}

fn assert_numbers(got: &[f64], want: &[f64], within: f64, what: &str) {
    assert!(!got.is_empty(), "{what}: there is something to compare");
    assert_eq!(got.len(), want.len(), "{what}: as many numbers");
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() <= within, "{what}: {a} for {b}");
    }
}

/// The numbers of the lines of an `.excalidraw` scene: each element's place, size and points.
fn scene_numbers(file: &[u8]) -> Vec<f64> {
    let scene: Json = serde_json::from_slice(file).unwrap();
    let mut out = Vec::new();
    for element in scene["elements"].as_array().unwrap() {
        out.extend(["x", "y", "width", "height"].map(|k| element[k].as_f64().unwrap_or(0.0)));
        for point in element["points"].as_array().into_iter().flatten() {
            out.extend(point.as_array().into_iter().flatten().filter_map(Json::as_f64));
        }
    }
    out
}

/// The content of a `.drawio` file between its root tags: what it draws, with no time of the save.
fn drawing_of(file: &str) -> &str {
    let from = file.find("<root>").expect("a root");
    &file[from..file.rfind("</root>").expect("its end")]
}

#[test]
fn drawn_arcs_give_the_same_svg_pdf_drawio_and_excalidraw_as_arc_to_rows() {
    let (mut drawn, mut arc_to) = (arc_and_bends(), with_arc_to_rows(arc_and_bends()));
    assert_elliptical(&drawn);
    let dir = Dir::new();
    for (session, name) in [(&mut drawn, "drawn"), (&mut arc_to, "arc_to")] {
        for ext in ["svg", "pdf", "excalidraw"] {
            run(session, "file.export", json!({"path": dir.path(&format!("{name}.{ext}")), "page": 1}));
        }
        run(session, "file.save_as", json!({"path": dir.path(&format!("{name}.drawio"))}));
    }
    let text = |name: &str| String::from_utf8(dir.read(name)).unwrap();
    for attribute in ["d", "transform"] {
        let (a, b) = (attribute_numbers(&text("drawn.svg"), attribute), attribute_numbers(&text("arc_to.svg"), attribute));
        if attribute == "d" || !a.is_empty() {
            assert_numbers(&a, &b, 1.0e-2, &format!("svg {attribute}"));
        }
    }
    let boxes = |name: &str| {
        let seen = readback::read(&dir.read(name));
        seen.paths.iter().flat_map(|p| [p.bbox.x0, p.bbox.y0, p.bbox.x1, p.bbox.y1]).collect::<Vec<_>>()
    };
    assert_numbers(&boxes("drawn.pdf"), &boxes("arc_to.pdf"), 1.0e-2, "pdf");
    assert_numbers(&scene_numbers(&dir.read("drawn.excalidraw")), &scene_numbers(&dir.read("arc_to.excalidraw")), 1.0e-2, "excalidraw");
    assert_eq!(drawing_of(&text("drawn.drawio")), drawing_of(&text("arc_to.drawio")), "drawio");
}

/// A level connector across the page at the height `y`, from `from` to `to`.
fn connector(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}})))
}

#[test]
fn line_jumps_over_a_drawn_arc_are_those_over_an_arc_to_row() {
    let (mut drawn, mut arc_to) = (arc_and_bends(), with_arc_to_rows(arc_and_bends()));
    assert_elliptical(&drawn);
    let mut seen = Vec::new();
    for s in [&mut drawn, &mut arc_to] {
        let before = [rows(doc(s), 1), rows(doc(s), 2), rows(doc(s), 3)];
        // Two connectors cross the arcs and each other, and two more cross in the clear, so that there is a jump to draw.
        let ids = [
            connector(s, (0.5, 2.0), (9.0, 2.0)),
            connector(s, (6.5, 0.5), (6.5, 6.0)),
            connector(s, (4.0, 6.5), (9.0, 6.5)),
            connector(s, (7.5, 5.5), (7.5, 7.5)),
        ];
        run(s, "connector.line_jumps", json!({"code": 1}));
        let d = doc(s);
        assert_eq!([rows(d, 1), rows(d, 2), rows(d, 3)], before, "a drawn arc takes no jump");
        seen.push(ids.map(|id| rows(d, id)));
        assert_eq!(check_session(s), Ok(()));
    }
    assert!(seen[0][2].iter().any(|(kind, _)| kind == "ArcTo"), "the level connector in the clear jumps: {seen:?}");
    assert_eq!(seen[0], seen[1], "the arcs take no part either way");
}

/// Where the outlines of the drawing pull the place `p`.
fn pulled(d: &Document, p: (f64, f64)) -> Snapped {
    let strength = Strength { geometry: 999, ..Strength::default() };
    let settings = SnapSettings { snap: true, glue: true, glue_geometry: true, strength, ..SnapSettings::none() };
    let page = SnapPage::read(d, 1).unwrap();
    snap(d, &page, &settings, &Query { subject: Subject::Point(p), using: Use::Connect, moving: &[], own_points: &[], zoom: 96.0 })
}

#[test]
fn a_point_snaps_to_the_outline_of_a_drawn_arc_as_to_an_arc_to_row() {
    let (drawn, arc_to) = (arc_and_bends(), with_arc_to_rows(arc_and_bends()));
    assert_elliptical(&drawn);
    for probe in [(6.3, 2.4), (3.4, 2.0), (0.6, 2.2), (2.0, 4.6)] {
        let (a, b) = (pulled(doc(&drawn), probe), pulled(doc(&arc_to), probe));
        let (pa, pb) = (a.apply(probe), b.apply(probe));
        assert!((pa.0 - pb.0).hypot(pa.1 - pb.1) < 1.0e-6, "{probe:?}: {pa:?} for {pb:?}");
        assert_eq!(a.glue, b.glue, "{probe:?}");
    }
    // The Pencil's shape of two bends has a box, so its outline is a target (a drawn line, being 1-D, is none): the right bend is met at its middle.
    let met = pulled(doc(&drawn), (3.4, 2.0));
    let at = met.apply((3.4, 2.0));
    assert!(met.glue.is_some() && (at.0 - 3.3).hypot(at.1 - 2.0) < 1.0e-4, "the bend's outline is met: {at:?}");
}

#[test]
fn fragment_cuts_a_rectangle_with_a_drawn_arc_as_with_an_arc_to_row() {
    let (mut drawn, mut arc_to) = (arc_and_bends(), with_arc_to_rows(arc_and_bends()));
    assert_elliptical(&drawn);
    let mut made = Vec::new();
    for s in [&mut drawn, &mut arc_to] {
        // The Arc tool's arc crosses the upper left corner of the rectangle, and so cuts it in two.
        let rectangle = draw(s, "rectangle", json!([[5.5, 1.0], [7.5, 2.5]]));
        let result = run(s, "shape.fragment", json!({"ids": [rectangle, 1]}));
        let ids: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|sh| sh.id).filter(|id| ![2, 3].contains(id)).collect();
        assert_eq!(ids.len(), 2, "{result}");
        made.push(ids.iter().map(|id| on_page(doc(s), *id)).collect::<Vec<_>>());
        assert_eq!(check_session(s), Ok(()));
    }
    for (a, b) in made[0].iter().zip(&made[1]) {
        assert_points(a, b, 1.0e-6, "a piece");
    }
}
