use std::f64::consts::PI;

use kurbo::{ParamCurveNearest as _, Shape as _};

use super::super::round;
use super::*;

/// A step of an outline: a line to a point, or an arc of a circle round a middle by an angle in radians.
enum Go {
    To(f64, f64),
    Round((f64, f64), f64),
}

fn path(text: &str) -> BezPath {
    BezPath::from_svg(text).expect("the test's own path")
}

/// The distance from `at` to the outline.
fn off(outline: &BezPath, at: Point) -> f64 {
    outline.segments().map(|segment| segment.nearest(at, 1.0e-12).distance_sq.sqrt()).fold(f64::INFINITY, f64::min)
}

/// The outline that begins at `start` and goes by these steps.
fn walk(start: (f64, f64), steps: &[Go], closed: bool) -> BezPath {
    let mut out = BezPath::new();
    let mut pen = Point::new(start.0, start.1);
    out.move_to(pen);
    for step in steps {
        match *step {
            Go::To(x, y) => {
                pen = Point::new(x, y);
                out.line_to(pen);
            }
            Go::Round(middle, sweep) => {
                let middle = Point::new(middle.0, middle.1);
                let arc = kurbo::Arc::new(middle, ((pen - middle).hypot(), (pen - middle).hypot()), (pen - middle).atan2(), sweep, 0.0);
                arc.to_cubic_beziers(1.0e-9, |a, b, to| {
                    out.curve_to(a, b, to);
                    pen = to;
                });
            }
        }
    }
    if closed {
        out.close_path();
    }
    out
}

/// The corners of an outline of one subpath.
fn cuts(outline: &BezPath, radius: f64) -> Vec<Cut> {
    Outline::of(outline.elements()).expect("a subpath").corners(radius).into_iter().flatten().collect()
}

/// Each arc has the radius asked for, touches both sides of its corner, and the new outline is all of arcs and of parts of the old one.
fn assert_touches(outline: &BezPath, radius: f64, corners: usize) -> Vec<Cut> {
    let segments: Vec<PathSeg> = Outline::of(outline.elements()).expect("a subpath").segments;
    let found = cuts(outline, radius);
    assert_eq!(found.len(), corners, "corners of {}", outline.to_svg());
    for Cut { corner, before, after } in &found {
        assert!((corner.radius - radius).abs() < 1.0e-9, "{corner:?}");
        // Between two lines the place is told by the point alone.
        let places = [(corner.a, *before), (corner.b, *after)].into_iter().filter(|(_, (_, along))| *along > 0.0 && *along < 1.0);
        for (at, (segment, along)) in places {
            let step = 1.0e-6;
            let way = segments[segment].eval(along + step) - segments[segment].eval(along - step);
            let spoke = at - corner.center;
            assert!((spoke.hypot() - radius).abs() < 1.0e-9 && at.distance(segments[segment].eval(along)) < 1.0e-9, "{corner:?}");
            assert!((spoke.dot(way) / (spoke.hypot() * way.hypot())).abs() < 1.0e-6, "the arc runs on into the side: {corner:?}");
        }
    }
    let rounded = round(outline, radius);
    for piece in rounded.segments() {
        for k in 0..=8 {
            let at = piece.eval(f64::from(k) / 8.0);
            let on_an_arc = found.iter().any(|c| ((at - c.corner.center).hypot() - c.corner.radius).abs() < 1.0e-3 * c.corner.radius);
            assert!(on_an_arc || off(outline, at) < 1.0e-6, "{at:?} is on neither");
        }
    }
    found
}

/// Every point of the new outline is in the old one or on it.
fn assert_within(outline: &BezPath, radius: f64) {
    for piece in round(outline, radius).segments() {
        for k in 0..=16 {
            let at = piece.eval(f64::from(k) / 16.0);
            assert!(outline.winding(at) != 0 || off(outline, at) < 1.0e-6, "{at:?} is outside at a radius of {radius}");
        }
    }
}

/// Half a disc of radius 0.5, its straight side along the x axis.
fn half_disc() -> BezPath {
    walk((-0.5, 0.0), &[Go::To(0.5, 0.0), Go::Round((0.0, 0.0), PI)], true)
}

/// What two discs of radius 1 share whose middles stand 1.6 apart: two arcs that meet in points at (-0.6, 0) and (0.6, 0).
fn lens() -> BezPath {
    let half = 0.6_f64.asin();
    walk((-0.6, 0.0), &[Go::Round((0.0, 0.8), 2.0 * half), Go::Round((0.0, -0.8), 2.0 * half)], true)
}

/// A square of 2 by 2 whose right side bulges out (or in, for a sweep below 0) by half an inch.
fn bulging(sweep: f64) -> BezPath {
    let middle = if sweep > 0.0 { (1.25, 1.0) } else { (2.75, 1.0) };
    walk((0.0, 0.0), &[Go::To(2.0, 0.0), Go::Round(middle, sweep), Go::To(0.0, 2.0)], true)
}

/// The angle of such a side: its circle has a radius of 1.25.
fn side_angle() -> f64 {
    2.0 * (1.0_f64 / 1.25).asin()
}

#[test]
fn a_corner_between_a_line_and_an_arc_touches_both() {
    for radius in [0.02, 0.1, 0.2] {
        let found = assert_touches(&half_disc(), radius, 2);
        // The middle stands the radius above the line, and the radius within the disc.
        let across = ((0.5 - radius).powi(2) - radius * radius).sqrt();
        for (cut, x) in found.iter().zip([-across, across]) {
            assert!(cut.corner.center.distance(Point::new(x, radius)) < 1.0e-6, "{:?}", cut.corner);
        }
        assert_within(&half_disc(), radius);
    }
}

#[test]
fn a_square_with_one_side_that_bulges_has_four_round_corners() {
    for radius in [0.08, 0.2, 0.5] {
        assert_touches(&bulging(side_angle()), radius, 4);
        assert_within(&bulging(side_angle()), radius);
        assert_touches(&bulging(-side_angle()), radius, 4);
        assert_within(&bulging(-side_angle()), radius);
    }
}

#[test]
fn the_point_of_two_arcs_gets_a_round_cap_and_the_figure_grows_shorter() {
    let found = assert_touches(&lens(), 0.1, 2);
    // The middle is on the axis, 0.9 from the middle of either disc.
    let across = (0.9_f64.powi(2) - 0.8 * 0.8).sqrt();
    assert!(found.iter().all(|c| (c.corner.center.x.abs() - across).abs() < 1.0e-6 && c.corner.center.y.abs() < 1.0e-6));
    let reach = round(&lens(), 0.1).bounding_box();
    assert!((reach.x1 - (across + 0.1)).abs() < 1.0e-4 && (reach.x0 + across + 0.1).abs() < 1.0e-4 && (reach.y1 - 0.2).abs() < 1.0e-6, "{reach:?}");
    assert_within(&lens(), 0.1);
}

#[test]
fn a_radius_past_the_sides_takes_half_of_the_shorter_one_along_the_curve() {
    // The straight side of half a disc is the shorter one: 1 inch. Half an inch along the arc is one radian, where the circle that also touches the straight side has this radius.
    let one = 1.0_f64.sin();
    let wanted = 0.5 * one / (1.0 + one);
    for radius in [0.3, 100.0] {
        let found = cuts(&half_disc(), radius);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|c| (c.corner.radius - wanted).abs() < 1.0e-6), "{found:?}");
        let on_the_arc = found.first().map(|c| c.corner.a).unwrap_or_default();
        assert!(on_the_arc.distance(Point::new(-0.5 * 1.0_f64.cos(), 0.5 * one)) < 1.0e-6, "{on_the_arc:?}");
        assert_within(&half_disc(), radius);
    }
    // The two corners of a lens meet in the middle of both arcs, and what is left is a circle.
    let circle = round(&lens(), 100.0);
    assert!((circle.area() - PI * 0.04).abs() < 1.0e-4 && (circle.bounding_box().width() - 0.4).abs() < 1.0e-4, "{}", circle.to_svg());
}

#[test]
fn a_circle_that_would_pass_half_of_a_side_is_made_smaller() {
    // Beside the bulging side the lower side is the shorter one, 2 inches. A circle of 1.1 inches touches the arc past one inch of it; the one that touches it there has this radius.
    let at = -side_angle() / 2.0 + 1.0 / 1.25;
    let wanted = (1.0 + 1.25 * at.sin()) / (1.0 + at.sin());
    let found = cuts(&bulging(side_angle()), 1.1);
    let beside: Vec<f64> = found.iter().map(|c| c.corner.radius).filter(|r| (r - 1.0).abs() > 1.0e-9).collect();
    assert_eq!((found.len(), beside.len()), (4, 2), "the corners at the left take half of the left side: {found:?}");
    assert!(beside.iter().all(|r| (r - wanted).abs() < 1.0e-6), "{beside:?} for {wanted}");
}

#[test]
fn each_arc_of_a_wave_is_a_side_of_its_own() {
    // A sheet 2 wide and 3 high with a wave of two arcs of 60 degrees and radius 1 along its foot. Beside the lower right corner the shorter side is one arc, and half of that leads to its lowest
    // point, where the circle that also touches the right side has a radius of half an inch.
    let high = 0.75_f64.sqrt();
    let wave = [Go::To(0.0, 3.0), Go::To(2.0, 3.0), Go::To(2.0, 0.0), Go::Round((1.5, high), -PI / 3.0), Go::Round((0.5, -high), PI / 3.0)];
    let found = cuts(&walk((0.0, 0.0), &wave, true), 100.0);
    assert_eq!(found.len(), 4, "the wave itself has no corner");
    let lowest = Point::new(1.5, high - 1.0);
    let corner =
        found.iter().map(|c| c.corner).find(|c| c.b.distance(lowest) < 1.0e-6).expect("the arc of the lower right corner ends at the lowest point");
    assert!((corner.radius - 0.5).abs() < 1.0e-6 && corner.a.distance(Point::new(2.0, high - 0.5)) < 1.0e-6, "{corner:?}");
}

#[test]
fn a_smooth_join_is_no_corner_however_many_pieces_a_curve_has() {
    // Fifty waves, an arc in five hundred pieces, a line that runs on into an arc, and arcs that run on into each other.
    let mut waves = BezPath::new();
    waves.move_to((0.0, 0.0));
    for i in 0..50 {
        let (x, up) = (f64::from(i), if i % 2 == 0 { 1.0 } else { -1.0 });
        waves.curve_to((x + 1.0 / 3.0, up / 3.0), (x + 2.0 / 3.0, up / 3.0), (x + 1.0, 0.0));
    }
    let fine: Vec<Go> = (0..500).map(|_| Go::Round((0.0, 0.0), PI / 500.0)).collect();
    let smooth =
        [waves, walk((1.0, 0.0), &fine, false), walk((0.0, 0.0), &[Go::To(2.0, 0.0), Go::Round((2.0, 1.0), 1.0), Go::Round((2.0, 1.0), 1.0)], false)];
    for outline in smooth {
        for radius in [0.01, 0.5, 100.0] {
            assert_eq!(round(&outline, radius).elements(), outline.elements());
        }
    }
}

#[test]
fn a_flat_corner_beside_a_curve_stays_and_one_between_two_lines_does_not() {
    // A line, then an arc that leaves it at an angle.
    let flat = |degrees: f64| {
        let turn = degrees.to_radians();
        walk((-2.0, 0.0), &[Go::To(0.0, 0.0), Go::Round((-turn.sin(), turn.cos()), 1.0)], false)
    };
    for radius in [0.08, 0.2, 0.5, 100.0] {
        assert_eq!(round(&flat(9.0), radius).elements(), flat(9.0).elements(), "at a radius of {radius}");
        assert_eq!(cuts(&flat(11.0), radius).len(), 1, "at a radius of {radius}");
    }
    let turn = 9.0_f64.to_radians();
    let lines = walk(
        (-2.0, 0.0),
        &[
            Go::To(0.0, 0.0),
            Go::To(2.0 * turn.cos(), 2.0 * turn.sin()),
            Go::Round((2.0 * turn.cos() - turn.sin(), 2.0 * turn.sin() + turn.cos()), 1.0),
        ],
        false,
    );
    assert_eq!(cuts(&lines, 0.2).len(), 1, "two lines at 9 degrees are rounded as they always were");
}

#[test]
fn the_ends_of_an_open_path_are_no_corners_beside_a_curve() {
    let open = walk((-0.5, 0.0), &[Go::To(0.5, 0.0), Go::Round((0.0, 0.0), 2.0)], false);
    let found = assert_touches(&open, 0.1, 1);
    assert!(found.iter().all(|c| c.corner.center.x > 0.0));
    let (first, last) = (open.elements().first().copied(), open.segments().last().map(|s| s.end()));
    let rounded = round(&open, 0.1);
    assert_eq!(rounded.elements().first().copied(), first);
    assert!(rounded.segments().last().map(|s| s.end()).zip(last).is_some_and(|(a, b)| a.distance(b) < 1.0e-12));
}

#[test]
fn a_closed_outline_may_begin_anywhere_on_a_curve() {
    // The half disc begun on its arc, so near its right corner that the corner takes the stretch round the start away, and at the top.
    for angle in [0.1_f64, PI / 2.0] {
        let start = (0.5 * angle.cos(), 0.5 * angle.sin());
        let begun = walk(start, &[Go::Round((0.0, 0.0), PI - angle), Go::To(0.5, 0.0), Go::Round((0.0, 0.0), angle)], true);
        for radius in [0.1, 0.2, 100.0] {
            let (one, other) = (round(&begun, radius), round(&half_disc(), radius));
            assert!((one.area() - other.area()).abs() < 1.0e-6, "{} and {}", one.to_svg(), other.to_svg());
            assert_eq!(one.elements().iter().filter(|el| matches!(el, PathEl::MoveTo(_))).count(), 1);
            assert!(one.segments().all(|piece| off(&other, piece.eval(0.5)) < 1.0e-5), "{}", one.to_svg());
        }
    }
}

#[test]
fn a_drop_that_meets_itself_in_a_point_gets_a_cap() {
    let drop = path("M0,0 C2,1.5 2,-1.5 0,0 Z");
    let found = assert_touches(&drop, 0.05, 1);
    assert!(found.iter().all(|c| c.corner.center.x > 0.05 && c.corner.center.y.abs() < 1.0e-6));
    assert_within(&drop, 0.05);
    assert_within(&drop, 100.0);
}

#[test]
fn a_corner_beside_any_curve_has_the_same_construction() {
    // A quadratic, and a cubic that is no arc.
    let quadratic = path("M0,0 L2,0 Q 2.5,1.5 0,2 Z");
    assert_touches(&quadratic, 0.1, 3);
    assert_within(&quadratic, 0.1);
    let free = path("M0,0 L3,0 C4,1 1,1.5 2,3 L0,3 Z");
    assert_touches(&free, 0.1, 4);
    assert_within(&free, 0.1);
}

#[test]
fn a_line_that_runs_on_into_a_curve_is_a_side_of_its_own_even_where_the_curve_starts_slowly() {
    // The first control point of the curve lies on its start, so it has no speed there and no bend is known.
    let slow = path("M0,0 L3,0 C3,0 3.5,0 3.5,0.5 L0,0.5 Z");
    let segments = Outline::of(slow.elements()).expect("a subpath").segments;
    let found = cuts(&slow, 100.0);
    assert_eq!(found.len(), 3);
    let beside = found.iter().find(|c| c.before.0 == 1).expect("a corner at (3.5, 0.5)");
    let (left, whole) = (walked(&segments[1], beside.before.1), walked(&segments[1], 1.0));
    assert!((left - whole / 2.0).abs() < 1.0e-6, "the corner takes half of the curve and nothing of the line: {left} of {whole}");
    assert_within(&slow, 100.0);
}

#[test]
fn what_a_rounding_cuts_away_is_told_corner_by_corner_for_every_subpath() {
    let mut both = half_disc();
    both.extend(path("M5,0 L7,0 L7,2 L5,2 Z"));
    let found = cut_corners(&both, 0.1);
    let corners: Vec<Point> = found.iter().map(|c| c.corner).collect();
    assert_eq!(corners, [(-0.5, 0.0), (0.5, 0.0), (5.0, 0.0), (7.0, 0.0), (7.0, 2.0), (5.0, 2.0)].map(Point::from));
    // Between two straight sides at a right angle the arc stands 0.41 of the radius off the corner.
    let square = found[3];
    assert!(square.before.distance(Point::new(6.9, 0.0)) < 1.0e-9 && square.after.distance(Point::new(7.0, 0.1)) < 1.0e-9, "{square:?}");
    assert!((square.depth - 0.1 * (2.0_f64.sqrt() - 1.0)).abs() < 1.0e-9);
    // In the half disc the circle stands 0.1 above the straight side, so its middle is the root of 0.15 from the middle of that.
    let across = 0.15_f64.sqrt();
    assert!(found[1].before.distance(Point::new(across, 0.0)) < 1.0e-6);
    assert!((found[1].depth - ((0.5 - across).hypot(0.1) - 0.1)).abs() < 1.0e-6, "{:?}", found[1]);
    assert!(cut_corners(&both, 0.0).is_empty());
}

#[test]
fn an_arc_of_any_size_is_few_segments_and_one_of_no_number_is_none() {
    let of = |radius: f64, sweep: f64| {
        let arc = kurbo::Arc::new((0.0, 0.0), (radius, radius / 2.0), 0.0, sweep, 0.0);
        arc_segments(Point::new(radius, 0.0), Point::new(radius * sweep.cos(), radius / 2.0 * sweep.sin()), &arc)
    };
    for radius in [1.0e-9, 1.0, 1.0e9, 1.0e100] {
        let pieces = of(radius, 6.0).expect("an arc");
        assert!(pieces.len() <= 33, "{} pieces for a radius of {radius}", pieces.len());
        assert_eq!(pieces.first().map(|s| s.start()), Some(Point::new(radius, 0.0)));
        assert!(pieces.windows(2).all(|two| two[0].end() == two[1].start()));
        assert_eq!(pieces.last().map(|s| s.end()), Some(Point::new(radius * 6.0_f64.cos(), radius / 2.0 * 6.0_f64.sin())));
    }
    for (radius, sweep) in [(f64::INFINITY, 1.0), (f64::NAN, 1.0), (0.0, 1.0), (1.0, f64::NAN), (1.0, 1.0e9)] {
        assert!(of(radius, sweep).is_none(), "{radius} {sweep}");
    }
}

#[test]
fn numbers_that_make_no_outline_end_the_search() {
    let mut odd: Vec<BezPath> = [
        // A curve whose control points lie on its ends, one that goes nowhere, and one that turns back on itself.
        "M0,0 L1,0 C1,0 1,1 1,1 L0,1 Z",
        "M0,0 L1,0 C1,0 1,0 1,0 L1,1 Z",
        "M0,0 L1,0 C 0.5,0 0.2,0 0,0 Z",
        "M0,0 C1,1 -1,1 0,0 C1,-1 -1,-1 0,0 Z",
        "M0,0 C0,0 0,0 1e-9,0 L0,1 Z",
        "M0,0 L1e150,0 C1e150,1e150 1e151,1e150 0,1e150 Z",
        "M1e9,1e9 L1000000001,1e9 C 1000000001.5,1000000000.5 1000000001,1000000001 1e9,1000000001 Z",
    ]
    .iter()
    .map(|text| path(text))
    .collect();
    let mut none = path("M0,0 L1,0");
    none.curve_to((f64::NAN, 0.0), (1.0, f64::INFINITY), (0.0, 1.0));
    none.close_path();
    odd.push(none);
    for outline in odd {
        for radius in [1.0e-9, 0.1, 100.0, f64::MAX] {
            let rounded = round(&outline, radius);
            assert!(!rounded.elements().is_empty());
            let finite = |path: &BezPath| path.elements().iter().all(PathEl::is_finite);
            assert!(finite(&rounded) || !finite(&outline), "{} at {radius}", rounded.to_svg());
        }
    }
}

#[test]
fn two_sides_that_fold_back_on_each_other_get_a_cap_where_their_bends_part_them() {
    // A line to the right, and half an ellipse that leaves its end to the left: the horn between them opens by the bend of the ellipse alone.
    let horn = path("M0,2 L2,2 C 1.889543,2 1.8,1.552285 1.8,1 C 1.8,0.447715 1.889543,0 2,0 L0,0 Z");
    let found = assert_touches(&horn, 0.12, 4);
    assert!(found.iter().filter(|c| c.corner.center.x > 1.0).all(|c| c.corner.center.x < 1.9), "both horns are shorter: {found:?}");
    assert_within(&horn, 0.12);
    // A curve that goes back on itself leaves no room.
    let back = path("M0,0 C1,0 2,1 3,3 C2,1 1,0 0,0");
    assert_eq!(round(&back, 0.1).elements(), back.elements());
}

#[test]
fn a_line_that_is_left_nothing_of_is_drawn_by_the_arcs_alone() {
    // A short line between two arcs: the corners at its ends take all of it.
    let short = walk((-0.1, 0.0), &[Go::To(0.1, 0.0), Go::Round((0.0, 0.0), PI)], true);
    assert_within(&short, 5.0);
    let rounded = round(&short, 5.0);
    assert!(rounded.segments().all(|piece| piece.eval(0.5).y > 0.0 || piece.start().distance(piece.end()) < 0.21), "{}", rounded.to_svg());
}

/// The length of a segment from its start to this share of it.
fn walked(segment: &PathSeg, along: f64) -> f64 {
    length_to(&cubic_of(segment), along)
}

#[test]
fn any_two_arcs_and_lines_that_meet_are_touched_within_half_of_the_shorter_one() {
    // Two sides out of the origin, each a line or an arc of any bend and length, in 4,000 pairs of a fixed row of numbers.
    let mut seed = 20_261_230_u64;
    let mut any = |from: f64, to: f64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        from + (to - from) * (f64::from(u32::try_from(seed >> 40).unwrap_or(0)) / 16_777_216.0)
    };
    let mut side = || {
        let (way, bend, long) = (any(-PI, PI), any(-4.0, 4.0), any(0.3, 2.0));
        if any(0.0, 1.0) < 0.3 || bend.abs() < 0.05 {
            return (vec![Go::To(long * way.cos(), long * way.sin())], long);
        }
        // An arc that leaves the origin in the direction `way` and bends by `bend`, up to three radians round.
        let sweep = (bend * long).clamp(-3.0, 3.0);
        (vec![Go::Round((-way.sin() / bend, way.cos() / bend), sweep)], sweep.abs() / bend.abs())
    };
    let (mut whole, mut limited) = (0, 0);
    for round_no in 0..4_000 {
        let radius = [0.02, 0.1, 0.4, 5.0][round_no % 4];
        let ((before, long_before), (after, long_after)) = (side(), side());
        // The first side is walked back to the origin.
        let mut outline = walk((0.0, 0.0), &before, false).reverse_subpaths();
        outline.extend(walk((0.0, 0.0), &after, false).elements().iter().skip(1).copied());
        let segments = Outline::of(outline.elements()).expect("a subpath").segments;
        let half = long_before.min(long_after) / 2.0;
        for Cut { corner, before, after } in cuts(&outline, radius) {
            assert!(corner.radius <= radius * (1.0 + 1.0e-9), "{corner:?}");
            let joint = segments
                .iter()
                .position(|s| s.start().distance(Point::ZERO) < 1.0e-9 && s.end().distance(Point::ZERO) > 1.0e-9)
                .expect("the second side");
            let taken_before = segments[before.0..joint].iter().map(|s| walked(s, 1.0)).sum::<f64>() - walked(&segments[before.0], before.1);
            let taken_after = segments[joint..after.0].iter().map(|s| walked(s, 1.0)).sum::<f64>() + walked(&segments[after.0], after.1);
            assert!(
                taken_before <= half + 1.0e-4 && taken_after <= half + 1.0e-4,
                "{taken_before} and {taken_after} of {half}: {}",
                outline.to_svg()
            );
            for (segment, along) in [before, after] {
                let way = segments[segment].eval((along + 1.0e-6).min(1.0)) - segments[segment].eval((along - 1.0e-6).max(0.0));
                let spoke = segments[segment].eval(along) - corner.center;
                assert!(
                    (spoke.hypot() - corner.radius).abs() < 1.0e-6 && (spoke.dot(way) / (spoke.hypot() * way.hypot())).abs() < 1.0e-3,
                    "{corner:?} of {}",
                    outline.to_svg()
                );
            }
            if corner.radius >= radius * (1.0 - 1.0e-9) { whole += 1 } else { limited += 1 }
        }
    }
    assert!(whole > 1_500 && limited > 800, "{whole} of the whole radius and {limited} of a smaller one");
}
