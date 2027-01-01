//! No record of the writer's paints a path by stroking it. A program that breaks an EMF into shapes drops `EMR_STROKEPATH`
//! and `EMR_STROKEANDFILLPATH`, so outlines and lines are written as GDI's polygon, polyline and polybezier records instead. Every case the
//! tester made is here: a filled and outlined shape, a bare line, a dashed line, a curve and a group.

use diacraft_color::Rgba;
use diacraft_emf::{ExportError, is_nothing_drawn};
use diacraft_render::{Paint, Target};
use kurbo::{Cap, Join};

use crate::support::{body, line, poly, target, target_dual};

const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };
const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
const BLUE: Rgba = Rgba { r: 0, g: 0, b: 255, a: 255 };

/// No record strokes a path: no `EMR_STROKEPATH` (64) and no `EMR_STROKEANDFILLPATH` (63); and the stroke is drawn by one of `drawn`, the
/// record kinds the writer uses for this fixture's outline.
fn no_path_strokes(bytes: &[u8], drawn: &[u32]) {
    let types: Vec<u32> = body(bytes).iter().map(|r| r.0).collect();
    assert!(!types.contains(&63), "EMR_STROKEANDFILLPATH: {types:?}");
    assert!(!types.contains(&64), "EMR_STROKEPATH: {types:?}");
    assert!(drawn.iter().any(|t| types.contains(t)), "the stroke is drawn by one of {drawn:?}: {types:?}");
}

fn rect() -> kurbo::BezPath {
    poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75), (0.25, 0.75)], true)
}

/// A red rectangle with a black outline, filled and stroked on one path: the tester's vanished shape.
#[test]
fn a_filled_and_outlined_shape_writes_no_stroked_path() {
    let mut t = target(2.0, 1.0);
    let path = rect();
    t.fill(&path, &Paint::Solid(RED), false);
    t.stroke(&path, &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    no_path_strokes(&t.finish().unwrap(), &[91]);
}

/// A bare line.
#[test]
fn a_bare_line_writes_no_stroked_path() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.5), (1.75, 0.5)], false), &line(2.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    no_path_strokes(&t.finish().unwrap(), &[86]);
}

/// A dashed line, each dash its own piece.
#[test]
fn a_dashed_line_writes_no_stroked_path() {
    let mut t = target(3.0, 0.5);
    let stroke = line(2.0, Cap::Butt, Join::Miter).with_dashes(0.0, [14.0 / 72.0, 10.0 / 72.0]);
    t.stroke(&poly(&[(0.25, 0.25), (2.75, 0.25)], false), &stroke, &Paint::Solid(BLACK));
    no_path_strokes(&t.finish().unwrap(), &[91]);
}

/// A curve.
#[test]
fn a_curve_writes_no_stroked_path() {
    let mut t = target(1.0, 1.0);
    let mut p = kurbo::BezPath::new();
    p.move_to((0.1, 0.1));
    p.curve_to((0.1, 0.9), (0.9, 0.9), (0.9, 0.1));
    t.stroke(&p, &line(2.0, Cap::Round, Join::Round), &Paint::Solid(BLUE));
    no_path_strokes(&t.finish().unwrap(), &[85]);
}

/// A group of two filled and outlined rounded rectangles, as one path of two figures.
#[test]
fn a_group_writes_no_stroked_path() {
    let mut t = target(2.0, 1.0);
    let mut p = kurbo::BezPath::new();
    for (cx, cy) in [(0.6, 0.5), (1.4, 0.5)] {
        let r = 0.25;
        p.move_to((cx - r, cy));
        p.curve_to((cx - r, cy - r), (cx + r, cy - r), (cx + r, cy));
        p.curve_to((cx + r, cy + r), (cx - r, cy + r), (cx - r, cy));
        p.close_path();
    }
    t.fill(&p, &Paint::Solid(RED), false);
    t.stroke(&p, &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    no_path_strokes(&t.finish().unwrap(), &[91]);
}

/// A round-capped line with subpaths that go nowhere writes the records of the line without them: seen through, where its outline is filled, and
/// dashed, where its dashes are stroked into an outline.
#[test]
fn a_subpath_that_goes_nowhere_leaves_no_dot() {
    for (stroke, color) in [
        (line(6.0, Cap::Round, Join::Round), Rgba { a: 128, ..RED }),
        (line(6.0, Cap::Round, Join::Round).with_dashes(0.0, [14.0 / 72.0, 10.0 / 72.0]), RED),
    ] {
        let draw = |nowhere: bool| {
            let mut t = target(2.0, 1.0);
            let mut p = poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75)], false);
            if nowhere {
                p.move_to((1.0, 0.5));
                p.line_to((1.0, 0.5));
                p.move_to((0.6, 0.5));
                p.close_path();
            }
            t.stroke(&p, &stroke, &Paint::Solid(color));
            t.finish().unwrap()
        };
        assert!(draw(true) == draw(false), "alpha {}, dashes {:?}", color.a, stroke.dash_pattern);
    }
}

/// A dot, a line far shorter than it is wide under round caps, is two points in GDI's records wherever it stands between two twips: a program may draw
/// nothing for a line of one point.
#[test]
fn a_dot_of_a_solid_line_is_two_points_wherever_it_stands() {
    const TWIP: f64 = 1.0 / 1440.0;
    let mut lost = Vec::new();
    for eighth in 0..8 {
        let x = 0.5 + f64::from(eighth) * TWIP / 8.0;
        let mut t = target(1.0, 1.0);
        t.stroke(&poly(&[(x, 0.5), (x + TWIP / 2.0, 0.5)], false), &line(4.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
        let records = body(&t.finish().unwrap());
        // The points of a polybezier, a polygon or a polyline follow its box and its count.
        let mut points: Vec<u32> = records.iter().filter(|r| [85, 86, 87].contains(&r.0)).flat_map(|r| r.1.iter().skip(5).copied()).collect();
        points.sort_unstable();
        points.dedup();
        if points.len() < 2 {
            lost.push(format!("{eighth}/8 of a twip: {points:x?}"));
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// The file of round or square lines 10 points wide, 0.5 inch above the foot of a 2 by 1 inch area, or why there is none.
fn lines_of(paths: &[kurbo::BezPath], cap: Cap, dual: bool) -> Result<Vec<u8>, ExportError> {
    let mut t = if dual { target_dual(2.0, 1.0) } else { target(2.0, 1.0) };
    for path in paths {
        t.stroke(path, &line(10.0, cap, Join::Round), &Paint::Solid(BLACK));
    }
    t.finish()
}

/// A line of no length, a closed one-point piece, and a long line with both beside it.
#[test]
fn a_piece_of_no_length_writes_nothing_under_any_cap() {
    let point = poly(&[(1.0, 0.5), (1.0, 0.5)], false);
    let closed_point = poly(&[(1.5, 0.5)], true);
    let long = poly(&[(0.25, 0.25), (1.75, 0.25)], false);
    let mut with = long.clone();
    with.extend(point.iter().chain(closed_point.iter()));
    for (cap, dual) in [(Cap::Round, false), (Cap::Square, false), (Cap::Round, true), (Cap::Square, true)] {
        let dots = lines_of(&[point.clone(), closed_point.clone()], cap, dual);
        assert!(dots.as_ref().is_err_and(is_nothing_drawn), "{cap:?}, dual {dual}: a dot: {dots:?}");
        let alone = lines_of(std::slice::from_ref(&long), cap, dual).unwrap();
        assert_eq!(lines_of(std::slice::from_ref(&with), cap, dual).unwrap(), alone, "{cap:?}, dual {dual}: beside a line");
    }
}
