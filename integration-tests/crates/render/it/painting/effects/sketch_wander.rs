//! How far a hand-drawn outline wanders, and how smoothly: sides that join smoothly are one curve,
//! a connector leaves its ends the way it goes, and a page's scale plays no part.

use diacraft_doc::Document;
use kurbo::{BezPath, CubicBez, Line, ParamCurve, ParamCurveNearest, PathEl, Point, Vec2};

use super::sketch_draw::{Call, calls_of, line, one_stroke, sketch, strokes};
use crate::support::*;

/// The cubics of a path, each with where it starts, and whether the path is closed.
fn cubics(path: &BezPath) -> (Vec<CubicBez>, bool) {
    let (mut last, mut start, mut closed, mut out) = (Point::ZERO, Point::ZERO, false, Vec::new());
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => (last, start) = (p, p),
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) => last = p,
            PathEl::CurveTo(a, b, p) => {
                out.push(CubicBez::new(last, a, b, p));
                last = p;
            }
            PathEl::ClosePath => {
                closed = true;
                last = start;
            }
        }
    }
    (out, closed)
}

/// Every joint between two cubics of the one stroke of `path`: the way in and the way out are one.
#[track_caller]
fn no_kink(path: &BezPath) {
    let (all, closed) = cubics(path);
    assert!(!closed, "nothing closes a stroke: {path:?}");
    assert_eq!(path.elements().iter().filter(|el| matches!(el, PathEl::MoveTo(_))).count(), 1, "{path:?}");
    for (i, pair) in all.windows(2).enumerate() {
        let (piece, next) = (pair[0], pair[1]);
        assert!(piece.p3.distance(next.p0) < 1.0e-9, "joint {i} is open");
        let (arriving, leaving) = ((piece.p3 - piece.p2).normalize(), (next.p1 - next.p0).normalize());
        assert!(arriving.dot(leaving) > 1.0 - 1.0e-9, "a kink at joint {i}: {arriving:?} then {leaving:?}");
    }
}

fn stroke_of(doc: &Document) -> BezPath {
    one_stroke(&calls_of(doc)).0
}

#[test]
fn an_ellipse_is_one_stroke_with_no_kink_that_does_not_quite_close() {
    let shape =
        geometry_of(shape_at(1, 0.5, 0.5, 3.0, 2.0), vec![("Ellipse", vec![("X", 1.5), ("Y", 1.0), ("A", 3.0), ("B", 1.0), ("C", 1.5), ("D", 2.0)])]);
    let path = stroke_of(&one_page(vec![sketch(shape, "5", "0.3")]));
    no_kink(&path);
    // It starts at the right end of the ellipse and comes back to it, each end moved by itself: 4 x 5 + 7 steps.
    let (all, _) = cubics(&path);
    let (first, last) = (all[0].p0, all[all.len() - 1].p3);
    let right_end = Point::new(3.5, 1.5);
    assert!(first.distance(right_end) <= 0.3 / 27.0 + 1.0e-9 && last.distance(right_end) <= 0.3 / 27.0 + 1.0e-9, "{first:?} {last:?}");
    assert!(first.distance(last) > 1.0e-4, "{first:?}");
}

#[test]
fn a_rounded_rectangle_has_no_kink_inside_a_stroke() {
    // SketchSeed 3 and the shape's ID 1: strokes of 4, 2 and 2 of its eight sides.
    let shape = sketch(rect(1, 0.5, 0.5, 2.0, 1.0).cell("Rounding", "0.25"), "5", "0.3").cell("SketchSeed", "3");
    let path = stroke_of(&one_page(vec![shape]));
    let mut strokes: Vec<Vec<CubicBez>> = Vec::new();
    let mut last = Point::ZERO;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                strokes.push(Vec::new());
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                strokes.last_mut().expect("a move first").push(CubicBez::new(last, a, b, p));
                last = p;
            }
            _ => panic!("strokes of curves: {path:?}"),
        }
    }
    assert_eq!(strokes.len(), 3, "{path:?}");
    for stroke in &strokes {
        for pair in stroke.windows(2) {
            let (arriving, leaving) = ((pair[0].p3 - pair[0].p2).normalize(), (pair[1].p1 - pair[1].p0).normalize());
            assert!(arriving.dot(leaving) > 1.0 - 1.0e-9, "a kink inside a stroke: {arriving:?} then {leaving:?}");
        }
    }
}

#[test]
fn a_connector_stays_within_the_change_over_the_steps_of_its_legs_and_moves_at_its_ends() {
    let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0)];
    let shape = geometry_of(
        shape_at(1, 0.5, 0.5, 2.0, 1.0),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 1.0)])],
    );
    let shape = geom_flag(shape, "NoFill", "1").cell("FillPattern", "0");
    let shifted: Vec<(f64, f64)> = corners.iter().map(|&(x, y)| (x + 0.5, y + 0.5)).collect();
    let corner = Point::new(shifted[1].0, shifted[1].1);
    for seed in ["1", "2", "3", "4", "5"] {
        let path = stroke_of(&one_page(vec![sketch(shape.clone(), "5", "0.4").cell("SketchSeed", seed)]));
        let (all, _) = cubics(&path);
        let (first, last) = (all[0].p0, all[all.len() - 1].p3);
        for (end, truth) in [(first, Point::new(0.5, 0.5)), (last, Point::new(2.5, 1.5))] {
            let off = end.distance(truth);
            assert!(off > 1.0e-9 && off <= 0.4 / 6.0 + 1.0e-9, "seed {seed}: an end {off} off");
        }
        // A corner inside a stroke comes out rounded: the legs are looked at away from it.
        let away = all.iter().flat_map(|c| (0..=16).map(|k| c.eval(f64::from(k) / 16.0))).filter(|p| p.distance(corner) > 0.5);
        let sides: Vec<Line> = shifted.windows(2).map(|w| Line::new(w[0], w[1])).collect();
        let worst = away.map(|p| sides.iter().map(|l| l.nearest(p, 0.0).distance_sq.sqrt()).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
        assert!(worst <= 0.4 / 6.0 + 1.0e-9, "seed {seed}: {worst}");
    }
}

#[test]
fn a_pages_scale_plays_no_part_in_the_wander_in_the_shapes_frame() {
    let drawn = |scale: &str, side: f64| {
        let shape = sketch(line(1, 1.0, 2.0, side), "5", "0.3");
        let doc = base().page(1, page(40.0, 40.0).cell("DrawingScale", scale).shape(shape)).build();
        let path = stroke_of(&doc);
        let paper = scale.parse::<f64>().expect("a number");
        cubics(&path).0.iter().flat_map(|c| [c.p0, c.p1, c.p2, c.p3]).map(|p| Vec2::new(p.x * paper - 1.0, p.y * paper - 2.0)).collect::<Vec<_>>()
    };
    let (plain, scaled) = (drawn("1", 20.0), drawn("10", 20.0));
    assert_eq!(plain.len(), scaled.len());
    for (a, b) in plain.iter().zip(&scaled) {
        assert!((*a - *b).hypot() < 1.0e-9, "{a:?} and {b:?}");
    }
    let worst = plain.iter().map(|p| p.y.abs()).fold(0.0, f64::max);
    assert!(worst > 0.005 && worst <= 0.05 + 1.0e-9, "0.3 ÷ 6 inch of the drawing: {worst}");
}

/// The filled paths of a drawing: with no fill on the shapes, the arrowheads.
fn filled(calls: &[Call]) -> Vec<BezPath> {
    calls.iter().filter_map(|c| if let Call::Fill(p, _) | Call::FillWith(p, _, _) = c { Some(p.clone()) } else { None }).collect()
}

/// A shape of lines through `points` with these arrows at both ends and no fill.
fn arrowed(points: &[(f64, f64)]) -> diacraft_testkit::build::ShapeBuilder {
    let mut rows = vec![("MoveTo", vec![("X", points[0].0), ("Y", points[0].1)])];
    rows.extend(points[1..].iter().map(|&(x, y)| ("LineTo", vec![("X", x), ("Y", y)])));
    let shape = geometry_of(shape_at(1, 0.5, 0.5, 3.0, 3.0), rows);
    geom_flag(shape, "NoFill", "1").cell("FillPattern", "0").cell("BeginArrow", "4").cell("EndArrow", "4").cell("LineWeight", "0.01")
}

#[test]
fn a_sketched_line_with_heads_is_one_stroke_with_its_arrowheads_at_its_two_ends() {
    let stairs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (3.0, 2.0), (3.0, 3.0)];
    for seed in ["1", "2", "3", "4", "5"] {
        let calls = calls_of(&one_page(vec![sketch(arrowed(&stairs), "5", "0.4").cell("SketchSeed", seed)]));
        let path = strokes(&calls).remove(0).0;
        assert_eq!(path.elements().iter().filter(|el| matches!(el, PathEl::MoveTo(_))).count(), 1, "seed {seed}: {path:?}");
        // Each head is a mark of its own, its tip on a moved end of the whole line.
        let heads = filled(&calls);
        let tips: Vec<Point> =
            heads.iter().flat_map(|p| p.elements()).filter_map(|el| if let PathEl::MoveTo(p) = el { Some(*p) } else { None }).collect();
        assert_eq!(tips.len(), 2, "seed {seed}: {heads:?}");
        for truth in [Point::new(0.5, 0.5), Point::new(3.5, 3.5)] {
            assert!(tips.iter().any(|t| t.distance(truth) <= 0.4 / 6.0 + 1.0e-9), "seed {seed}: no head at {truth:?}: {tips:?}");
        }
    }
}

#[test]
fn a_sketched_closed_outline_takes_no_arrowhead_from_its_open_strokes() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)];
    for seed in ["1", "2", "3", "4", "5"] {
        let calls = calls_of(&one_page(vec![sketch(arrowed(&square), "5", "0.4").cell("SketchSeed", seed)]));
        assert_eq!(filled(&calls), Vec::<BezPath>::new(), "seed {seed}");
    }
}

#[test]
fn a_1d_shape_is_drawn_by_hand_as_any_other_and_moves_at_its_ends() {
    // An arrow 2 in long whose tip is its End point (EndX): glue keeps that point, the picture moves.
    let arrow = |one_d: bool| {
        let rows = [(0.0, 0.25), (1.2, 0.25), (1.2, 0.0), (2.0, 0.5), (1.2, 1.0), (1.2, 0.75), (0.0, 0.75), (0.0, 0.25)];
        let mut geometry = vec![("MoveTo", vec![("X", rows[0].0), ("Y", rows[0].1)])];
        geometry.extend(rows[1..].iter().map(|&(x, y)| ("LineTo", vec![("X", x), ("Y", y)])));
        let shape = geometry_of(shape_at(1, 0.5, 1.0, 2.0, 1.0), geometry).cell("LocPinY", "0.5");
        let shape = if one_d { shape.cell("BeginX", "0.5").cell("BeginY", "1").cell("EndX", "2.5").cell("EndY", "1") } else { shape };
        sketch(geom_flag(shape, "NoFill", "1").cell("FillPattern", "0"), "5", "0.4")
    };
    assert_eq!(stroke_of(&one_page(vec![arrow(true)])), stroke_of(&one_page(vec![arrow(false)])));
}
