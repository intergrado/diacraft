//! The way a mark points and where the line under it is cut, when the line ends in a curve. The expected values are worked out here from
//! the rule: the mark points from its tip to the point of the line that lies as far from the tip, in a straight line, as its stop is.

use kurbo::{Arc, Shape as _, Size};

use super::super::*;
use crate::painting::effects::sketch::{Cells, Section, Sketcher};

/// The base of each size class in points, up to class 6.
const POINTS: [f64; 7] = [1.44, 1.8, 2.52, 3.24, 3.96, 9.0, 18.0];

/// The line weight of the measured drawing: 1 point.
const WEIGHT: f64 = 1.0 / 72.0;

/// The stop of each number used here, in `S`, and whether its rearmost closed part is solid.
const STOPS: [(i64, f64, bool); 5] = [(1, 0.0, false), (4, 1.75, true), (13, 2.75, true), (22, 4.35, false), (29, 3.0, false)];

/// An arc of 2 inch chord from (0, 0) to (2, 0) that rises `rise` inches, and the circle it lies on.
struct Bow {
    centre: Point,
    radius: f64,
}

impl Bow {
    fn new(rise: f64) -> Bow {
        let radius = (1.0 + rise * rise) / (2.0 * rise);
        Bow { centre: Point::new(1.0, rise - radius), radius }
    }

    /// The angle of an end of the arc, seen from the centre.
    fn angle(&self, at_begin: bool) -> f64 {
        let tip = tip_of(at_begin);
        (tip.y - self.centre.y).atan2(tip.x - self.centre.x)
    }

    /// The path, in `pieces` sub-arcs that are each cubics.
    fn path(&self, pieces: usize) -> BezPath {
        let (from, to) = (self.angle(true), self.angle(false));
        let step = (to - from) / pieces as f64;
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        for k in 0..pieces {
            let arc = Arc::new(self.centre, (self.radius, self.radius), from + step * k as f64, step, 0.0);
            arc.to_path(1.0e-10).elements().iter().skip(1).for_each(|el| path.push(*el));
        }
        path
    }

    /// The point of the circle that lies `distance` from an end of the arc, along the arc from that end.
    fn point_at(&self, at_begin: bool, distance: f64) -> Point {
        let turn = 2.0 * (distance / (2.0 * self.radius)).asin();
        // The angle falls along the arc from the begin, and rises from the end.
        let angle = self.angle(at_begin) + if at_begin { -turn } else { turn };
        self.centre + Vec2::from_angle(angle) * self.radius
    }

    /// The unit tangent at an end, pointing into the arc.
    fn tangent(&self, at_begin: bool) -> Vec2 {
        let radial = Vec2::from_angle(self.angle(at_begin));
        if at_begin { Vec2::new(radial.y, -radial.x) } else { Vec2::new(-radial.y, radial.x) }
    }
}

/// The unit `S` of a size class on a line of [`WEIGHT`], in inches.
fn unit_of(size: i64) -> f64 {
    POINTS[usize::try_from(size).expect("a class")] / 72.0 + WEIGHT
}

fn tip_of(at_begin: bool) -> Point {
    Point::new(if at_begin { 0.0 } else { 2.0 }, 0.0)
}

/// The marks of `number` at one end of `path`.
fn marked(path: &BezPath, number: i64, at_begin: bool, size: i64, see_through: bool) -> Ends {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    let request =
        Request { begin, end, begin_size: size, end_size: size, weight: WEIGHT, see_through, begin_custom: None, end_custom: None, tips: None };
    plan(path, &request, false).ends.expect("a mark is drawn")
}

/// The way a mark lies from its tip: every mark used here is the same on both sides of its axis, so the middle of its points is on it.
fn lie(ends: &Ends, tip: Point) -> Vec2 {
    let mut points: Vec<Point> = Vec::new();
    for el in ends.fill.elements().iter().chain(ends.strokes.elements()) {
        let point = match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => p,
            PathEl::ClosePath => continue,
        };
        if points.iter().all(|seen| seen.distance(point) > 1.0e-6) {
            points.push(point);
        }
    }
    let sum = points.iter().fold(Vec2::ZERO, |sum, p| sum + (*p - tip));
    (sum / points.len() as f64).normalize()
}

/// The angle from `a` to `b`, in degrees.
fn degrees(a: Vec2, b: Vec2) -> f64 {
    a.cross(b).atan2(a.dot(b)).to_degrees()
}

/// Where the shaft of a mark begins: the end of the path on the side of the mark.
fn shaft_end(shaft: &BezPath, at_begin: bool) -> Point {
    let segs = subpaths(shaft);
    let segs = segs.first().expect("a shaft");
    if at_begin { segs.first().expect("a piece").start() } else { segs.last().expect("a piece").end() }
}

#[test]
fn a_mark_on_an_arc_points_to_the_point_of_the_line_as_far_from_its_tip_as_its_stop() {
    let mut wrong = Vec::new();
    for (number, stop, solid) in STOPS {
        for rise in [0.3, 0.8] {
            let bow = Bow::new(rise);
            let path = bow.path(1);
            for size in [2, 4, 5, 6] {
                let s = unit_of(size);
                for at_begin in [false, true] {
                    for see_through in [false, true] {
                        let ends = marked(&path, number, at_begin, size, see_through);
                        let tip = tip_of(at_begin);
                        let want = if stop > 0.0 { (bow.point_at(at_begin, stop * s) - tip).normalize() } else { bow.tangent(at_begin) };
                        let turned = degrees(want, lie(&ends, tip));
                        if turned.abs() > 0.02 {
                            wrong.push(format!("{number} rise {rise} size {size} at_begin {at_begin}: turned {turned} degrees from the rule"));
                        }
                        let overlap = if solid && !see_through && stop > 0.0 { 0.1 } else { 0.0 };
                        let cut = (stop - overlap) * s;
                        let from = shaft_end(&ends.shaft, at_begin);
                        if (from.distance(tip) - cut).abs() > 1.0e-4 || (from.distance(bow.centre) - bow.radius).abs() > 1.0e-4 {
                            wrong.push(format!(
                                "{number} rise {rise} size {size} at_begin {at_begin} see_through {see_through}: the line begins {} from the tip, want {cut}",
                                from.distance(tip)
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} cases wrong, the first:\n{}", wrong.len(), wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn numbers_13_and_22_turn_by_the_measured_angles_on_the_steep_arc_at_size_6() {
    // The rise of 0.8 inch, size 6, 1 point: 13 is turned 20.7 degrees from the tangent and 22 is turned 34.1.
    let bow = Bow::new(0.8);
    let path = bow.path(1);
    for (number, angle) in [(13, 20.7), (22, 34.1)] {
        for at_begin in [false, true] {
            let turned = degrees(bow.tangent(at_begin), lie(&marked(&path, number, at_begin, 6, false), tip_of(at_begin)));
            assert!((turned.abs() - angle).abs() < 0.05, "{number} at_begin {at_begin}: turned {turned}, want {angle}");
        }
    }
}

#[test]
fn a_curve_drawn_with_many_pieces_is_one_curve() {
    let bow = Bow::new(0.8);
    let (one, many) = (bow.path(1), bow.path(97));
    for number in [13, 22, 29] {
        for at_begin in [false, true] {
            let tip = tip_of(at_begin);
            let (a, b) = (lie(&marked(&one, number, at_begin, 6, false), tip), lie(&marked(&many, number, at_begin, 6, false), tip));
            assert!(degrees(a, b).abs() < 0.01, "{number} at_begin {at_begin}: {a:?} {b:?}");
        }
    }
}

#[test]
fn both_ends_are_aimed_by_the_line_as_it_was_before_either_end_was_cut() {
    // 22 at the begin and 13 at the end of the same arc: each points as it does alone.
    let bow = Bow::new(0.8);
    let path = bow.path(1);
    let request = Request {
        begin: 22,
        end: 13,
        begin_size: 6,
        end_size: 6,
        weight: WEIGHT,
        see_through: false,
        begin_custom: None,
        end_custom: None,
        tips: None,
    };
    let both = plan(&path, &request, false).ends.expect("marks");
    // The shaft keeps the arc between them: it begins where 22's line begins and ends where 13's does.
    let begins = shaft_end(&both.shaft, true).distance(tip_of(true));
    let ends = shaft_end(&both.shaft, false).distance(tip_of(false));
    assert!((begins - 4.35 * unit_of(6)).abs() < 1.0e-4, "{begins}");
    assert!((ends - 2.65 * unit_of(6)).abs() < 1.0e-4, "{ends}");
}

/// A line that runs along x to (2, 0) and then curves up by a quarter circle of `radius`.
fn hooked(radius: f64) -> BezPath {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((2.0, 0.0));
    let handle = 0.552_284_749_830_793_6 * radius;
    path.curve_to((2.0 + handle, 0.0), (2.0 + radius, radius - handle), (2.0 + radius, radius));
    path
}

#[test]
fn a_curve_shorter_than_the_stop_has_its_mark_pointing_to_where_the_curve_begins() {
    let path = hooked(0.1);
    let tip = Point::new(2.1, 0.1);
    let ends = marked(&path, 13, false, 6, false);
    let want = (Point::new(2.0, 0.0) - tip).normalize();
    assert!(degrees(want, lie(&ends, tip)).abs() < 0.02, "{:?}", lie(&ends, tip));
    // The line is cut where it is as far from the tip as the stop says, past the curve on the straight part.
    let from = shaft_end(&ends.shaft, false);
    assert!((from.distance(tip) - 2.65 * unit_of(6)).abs() < 1.0e-4 && from.y.abs() < 1.0e-9, "{from:?}");
}

#[test]
fn a_curve_that_is_the_last_row_is_followed_only_to_the_corner_before_it() {
    // A flat cubic to (2, 0), a right angle, and then a short curve up to (2.02, 0.2): 14 (hollow, stop 3) points to (2, 0).
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((0.5, 0.05), (1.5, 0.05), (2.0, 0.0));
    path.curve_to((2.0, 0.07), (2.005, 0.14), (2.02, 0.2));
    let tip = Point::new(2.02, 0.2);
    let ends = marked(&path, 14, false, 6, false);
    let want = (Point::new(2.0, 0.0) - tip).normalize();
    assert!(degrees(want, lie(&ends, tip)).abs() < 0.02, "{:?}", lie(&ends, tip));
}

#[test]
fn a_straight_last_row_keeps_the_mark_along_it_however_short_it_is() {
    // A corner and a last piece of 14.4 points (0.2 inch) with 13 at size 6, whose stop is 52 points.
    let mut corner = BezPath::new();
    corner.move_to((0.0, 0.0));
    corner.line_to((3.0, 0.0));
    corner.line_to((3.0, 0.2));
    let along = lie(&marked(&corner, 13, false, 6, false), Point::new(3.0, 0.2));
    assert!(degrees(Vec2::new(0.0, -1.0), along).abs() < 0.02, "{along:?}");
    // A curve, then a straight row that goes on smoothly: the mark is along the row, and nothing of the curve turns it.
    let bow = Bow::new(0.8);
    let mut path = bow.path(1);
    let on = -bow.tangent(false);
    let tip = tip_of(false) + on * 0.2;
    path.line_to(tip);
    let along = lie(&marked(&path, 13, false, 6, false), tip);
    assert!(degrees(-on, along).abs() < 0.02, "{along:?}");
    // The same with a row too short to count as a jog at a corner: it is still the last row, and the curve does not turn the mark.
    let mut path = bow.path(1);
    let tip = tip_of(false) + on * 0.001;
    path.line_to(tip);
    let along = lie(&marked(&path, 13, false, 6, false), tip);
    assert!(degrees(-on, along).abs() < 0.02, "a row of 0.001 inch: {along:?}");
}

#[test]
fn the_point_is_the_first_one_along_the_curve_counted_from_the_tip() {
    // Three quarters and more of a circle of radius 1: going from the tip the line is first as far as the stop at one point, and again
    // near its other end. The mark points to the first.
    let radius = 1.0;
    let arc = Arc::new(Point::ZERO, (radius, radius), 0.0, 340_f64.to_radians(), 0.0);
    let path = arc.to_path(1.0e-10);
    let tip = Point::new(radius, 0.0);
    let turn = 2.0 * (2.75 * unit_of(6) / (2.0 * radius)).asin();
    let want = (Point::ZERO + Vec2::from_angle(turn) * radius - tip).normalize();
    let ends = marked(&path, 13, true, 6, false);
    assert!(degrees(want, lie(&ends, tip)).abs() < 0.02, "{:?} {want:?}", lie(&ends, tip));
}

#[test]
fn a_custom_end_lies_along_the_chord_to_where_its_line_stops_on_a_curve() {
    let bow = Bow::new(0.8);
    let path = bow.path(1);
    let mut strokes = BezPath::new();
    strokes.move_to((0.0, 0.0));
    strokes.line_to((-0.3, 0.0));
    let custom = CustomEnd { fill: BezPath::new(), strokes, parts: Vec::new(), upright: false, trim: 0.285 };
    let request = Request {
        begin: 0,
        end: 0,
        begin_size: 6,
        end_size: 6,
        weight: WEIGHT,
        see_through: false,
        begin_custom: None,
        end_custom: Some(custom),
        tips: None,
    };
    let ends = plan(&path, &request, false).ends.expect("a custom end");
    // The line stops where the arc is 0.285 from the tip in a straight line, and the end's own line of 0.3 runs from the tip through that place.
    let stop = shaft_end(&ends.shaft, false);
    assert!((stop.distance(tip_of(false)) - 0.285).abs() < 1.0e-4, "{stop:?}");
    let far = shaft_end(&ends.strokes, false);
    let want = tip_of(false) + (stop - tip_of(false)).normalize() * 0.3;
    assert!(far.distance(want) < 1.0e-4, "{far:?} {want:?}");
}

#[test]
fn a_path_of_a_hundred_thousand_pieces_is_aimed_and_cut_in_linear_time() {
    // A circle of radius 0.01 inch traced many times over, a quarter a piece: it never gets 0.7 inch from its tips, so that both ends walk
    // it all. Counted, not timed: the pieces looked at are a few times the pieces of the path, and no more.
    let pieces = 100_001_usize;
    let handle = 0.552_284_749_830_793_6 * 0.01;
    let mut path = BezPath::new();
    path.move_to((0.01, 0.0));
    let quarters = [
        ((0.01, handle), (handle, 0.01), (0.0, 0.01)),
        ((-handle, 0.01), (-0.01, handle), (-0.01, 0.0)),
        ((-0.01, -handle), (-handle, -0.01), (0.0, -0.01)),
        ((handle, -0.01), (0.01, -handle), (0.01, 0.0)),
    ];
    for k in 0..pieces {
        let (a, b, c) = quarters[k % 4];
        path.curve_to(a, b, c);
    }
    crate::tally::reset_aim_pieces();
    let request = Request {
        begin: 13,
        end: 13,
        begin_size: 6,
        end_size: 6,
        weight: WEIGHT,
        see_through: false,
        begin_custom: None,
        end_custom: None,
        tips: None,
    };
    let planned = plan(&path, &request, false);
    assert!(planned.ends.is_some());
    let walked = crate::tally::aim_pieces();
    assert!((pieces..=4 * pieces + 16).contains(&walked), "{walked} pieces looked at, of {pieces}");
}

/// A point given in points, in inches.
fn pt(x: f64, y: f64) -> Point {
    Point::new(x / 72.0, y / 72.0)
}

/// The angle of the axis of a mark from the x axis, counterclockwise, in degrees.
fn axis(ends: &Ends, tip: Point) -> f64 {
    degrees(Vec2::new(1.0, 0.0), lie(ends, tip))
}

#[test]
fn the_vector_end_v20_holds_the_axes_of_the_marks_on_an_arc_of_2_inches_that_rises_0_8() {
    // A weight of 1 point and size 6 at the beginning: the axis from the tip into the line, counterclockwise from the x axis.
    let bow = Bow::new(0.8);
    let path = bow.path(1);
    for (number, angle) in [(13, 56.59), (22, 43.27), (4, 64.30), (29, 54.60), (1, 77.32)] {
        let ends = marked(&path, number, true, 6, false);
        assert!((axis(&ends, Point::ZERO) - angle).abs() < 0.03, "{number}: {}", axis(&ends, Point::ZERO));
    }
    let shaft = |number: i64| shaft_end(&marked(&path, number, true, 6, false).shaft, true);
    // Number 10 is a disc on the vertex, which looks the same however it is turned: its stop is at the vertex and the line runs to it.
    assert!(shaft(10).distance(Point::ZERO) < 1.0e-9, "{:?}", shaft(10));
    assert!(shaft(22).distance(Point::new(0.8359, 0.7868)) < 2.0e-4, "{:?}", shaft(22));
    assert!(shaft(13).distance(Point::new(0.3770, 0.5890)) < 2.0e-4, "{:?}", shaft(13));
    assert!((shaft(13).distance(Point::ZERO) - 0.6993).abs() < 2.0e-4);
    let flat = Bow::new(0.3).path(1);
    for (number, angle) in [(13, 21.88), (22, 14.98), (1, 33.40)] {
        let got = axis(&marked(&flat, number, true, 6, false), Point::ZERO);
        assert!((got - angle).abs() < 0.03, "{number} rise 0.3: {got}");
    }
}

#[test]
fn the_vector_end_v21_holds_a_straight_last_row_of_14_4_points() {
    // The path (0, 0), (200, 0), (200, -14.4) in points, with 29 at size 4 and with 13 and 22 at size 6. Every stop is longer than the last row, so that nothing is cut and the stroke
    // runs on to the vertex under each (read since: the hollow 22 and the open 29 stopped at the corner before).
    let mut path = BezPath::new();
    path.move_to(pt(0.0, 0.0));
    path.line_to(pt(200.0, 0.0));
    path.line_to(pt(200.0, -14.4));
    let tip = pt(200.0, -14.4);
    for (number, size, shaft_at) in [(29, 4, tip), (13, 6, tip), (22, 6, tip)] {
        let ends = marked(&path, number, false, size, false);
        assert!((axis(&ends, tip) - 90.0).abs() < 0.02, "{number}: {}", axis(&ends, tip));
        assert!(shaft_end(&ends.shaft, false).distance(shaft_at) < 1.0e-9, "{number}: {:?}", shaft_end(&ends.shaft, false));
    }
}

#[test]
fn the_vector_end_v22_holds_a_curve_shorter_than_the_stop() {
    // A line from (0, 0) to (100, 0) and a quarter circle of radius 20 down to (120, -20), in points, with 13 at size 6 and with 4
    // at size 2. The tip is (120, -20), where the line runs straight down.
    let mut path = BezPath::new();
    path.move_to(pt(0.0, 0.0));
    path.line_to(pt(100.0, 0.0));
    let quarter = Arc::new(pt(100.0, -20.0), (20.0 / 72.0, 20.0 / 72.0), std::f64::consts::FRAC_PI_2, -std::f64::consts::FRAC_PI_2, 0.0);
    quarter.to_path(1.0e-10).elements().iter().skip(1).for_each(|el| path.push(*el));
    let tip = pt(120.0, -20.0);
    let off_tangent = |number: i64, size: i64| degrees(Vec2::new(0.0, 1.0), lie(&marked(&path, number, false, size, false), tip));
    assert!((off_tangent(13, 6) - 45.0).abs() < 0.03, "{}", off_tangent(13, 6));
    assert!((off_tangent(4, 2) - 8.86).abs() < 0.03, "{}", off_tangent(4, 2));
}

#[test]
fn the_vector_end_v22_holds_the_rule_on_a_line_drawn_by_hand() {
    // With the line, as heads it: one line from (0, 0) to (0.5, 0), seed 7, shape ID 1, amount 5 and line change
    // 0.3, with 13 at size 2 at its beginning, which is drawn at 4. The tip lies at (-0.0076, -0.0306) and the axis at 4.67 degrees, where
    // the tangent of the drawn curve is at 35.42.
    let rows = [diacraft_geom::GeomRow::MoveTo { x: 0.0, y: 0.0 }, diacraft_geom::GeomRow::LineTo { x: 0.5, y: 0.0 }];
    let cells = Cells::clamped(5.0, 0.3, 0.14, 0.0, 7.0);
    let sketcher = Sketcher { cells, id: 1, headed: true };
    let plan = sketcher.plan(&[Section { rows: &rows, stroke: true, fill: false }], Size::new(0.5, 0.0), 0.0).expect("within the cap");
    let drawn = sketcher.draw(&plan);
    let size = drawn_size(2, true);
    assert_eq!(size, 4);
    let request = Request {
        begin: 13,
        end: 0,
        begin_size: size,
        end_size: size,
        weight: WEIGHT,
        see_through: false,
        begin_custom: None,
        end_custom: None,
        tips: Some(drawn.tips.clone()),
    };
    let ends = super::super::plan(&drawn.stroke, &request, false).ends.expect("a mark is drawn");
    let tip = subpaths(&drawn.stroke).remove(0).first().expect("a piece").start();
    assert!(tip.distance(Point::new(-0.0076, -0.0306)) < 2.0e-4, "{tip:?}");
    assert!((axis(&ends, tip) - 4.67).abs() < 0.1, "{}", axis(&ends, tip));
}

/// The marks of `number` at one end of `path` in a drawing of an OpenDocument file, cut along the whole path.
fn marked_along(path: &BezPath, number: i64, at_begin: bool, size: i64, see_through: bool) -> Ends {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    let request =
        Request { begin, end, begin_size: size, end_size: size, weight: WEIGHT, see_through, begin_custom: None, end_custom: None, tips: None };
    plan_along_the_path(path, &request, false).ends.expect("a mark is drawn")
}

#[test]
fn a_mark_of_an_odg_drawing_on_an_arc_points_from_the_point_one_cut_before_its_end() {
    let mut wrong = Vec::new();
    for (number, stop, solid) in STOPS {
        if stop <= 0.0 {
            continue;
        }
        for rise in [0.3, 0.8] {
            let bow = Bow::new(rise);
            let path = bow.path(1);
            for size in [2, 4, 5, 6] {
                let s = unit_of(size);
                for at_begin in [false, true] {
                    for see_through in [false, true] {
                        let ends = marked_along(&path, number, at_begin, size, see_through);
                        let tip = tip_of(at_begin);
                        let overlap = if solid && !see_through { 0.1 } else { 0.0 };
                        let cut = (stop - overlap) * s;
                        let turn = cut / bow.radius;
                        let angle = bow.angle(at_begin) + if at_begin { -turn } else { turn };
                        let cut_place = bow.centre + Vec2::from_angle(angle) * bow.radius;
                        let want = (cut_place - tip).normalize();
                        let turned = degrees(want, lie(&ends, tip));
                        if turned.abs() > 0.02 {
                            wrong.push(format!(
                                "{number} rise {rise} size {size} at_begin {at_begin} see_through {see_through}: turned {turned} degrees from the rule"
                            ));
                        }
                        let from = shaft_end(&ends.shaft, at_begin);
                        if from.distance(cut_place) > 1.0e-4 {
                            wrong.push(format!(
                                "{number} rise {rise} size {size} at_begin {at_begin} see_through {see_through}: the line begins {} from the cut place",
                                from.distance(cut_place)
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} cases wrong, the first:\n{}", wrong.len(), wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}
