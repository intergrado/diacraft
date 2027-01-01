//! A line of an OpenDocument drawing points its marks from the cut to the tip.

use kurbo::{BezPath, ParamCurve as _, ParamCurveArclen as _, PathEl, Point, Shape as _, Vec2};

use crate::painting::line::ends::{CustomEnd, Ends, Request, SIZE_BASE, plan, plan_along_the_path, subpaths};

/// One millimetre in paper inches.
const MM: f64 = 1.0 / 25.4;

/// A path with straight pieces through `points` in millimetres.
fn path_mm(points: &[(f64, f64)]) -> BezPath {
    let mut path = BezPath::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        let at = Point::new(x * MM, y * MM);
        if i == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    path
}

/// A filled arrow `len` paper inches long, with its tip at the pin and its base a straight `len` behind it, trimmed by `len`.
fn arrow(len: f64) -> CustomEnd {
    let mut fill = BezPath::new();
    fill.move_to((0.0, 0.0));
    fill.line_to((-len, len / 4.0));
    fill.line_to((-len, -len / 4.0));
    fill.close_path();
    CustomEnd { fill, strokes: BezPath::new(), parts: Vec::new(), upright: false, trim: len }
}

fn custom_request(custom: CustomEnd, at_begin: bool) -> Request {
    Request {
        begin: 0,
        end: 0,
        begin_size: 2,
        end_size: 2,
        weight: 0.01,
        see_through: false,
        begin_custom: at_begin.then(|| custom.clone()),
        end_custom: (!at_begin).then_some(custom),
        tips: None,
    }
}

fn head_request(number: i64, at_begin: bool, size: i64, weight: f64, see_through: bool) -> Request {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    Request { begin, end, begin_size: size, end_size: size, weight, see_through, begin_custom: None, end_custom: None, tips: None }
}

fn marked_along(p: &BezPath, number: i64, at_begin: bool, size: i64, weight: f64, see_through: bool) -> Ends {
    plan_along_the_path(p, &head_request(number, at_begin, size, weight, see_through), false).ends.expect("a mark is drawn")
}

/// The middle of the back of a mark, from the two vertices of its filled outline that are not its tip.
fn base_centre(path: &BezPath, tip: Point) -> Point {
    let mut points: Vec<Point> = Vec::new();
    for el in path.elements() {
        if let PathEl::MoveTo(p) | PathEl::LineTo(p) = *el
            && p.distance(tip) > 1.0e-9
            && points.iter().all(|seen| seen.distance(p) > 1.0e-9)
        {
            points.push(p);
        }
    }
    assert_eq!(points.len(), 2, "a triangle behind its tip: {points:?}");
    let sum = points.iter().fold(Vec2::ZERO, |sum, p| sum + (*p - tip));
    tip + sum / points.len() as f64
}

/// Where the shaft ends on the side of the mark.
fn shaft_end(shaft: &BezPath, at_begin: bool) -> Point {
    let segs = subpaths(shaft);
    let line = segs.first().expect("a shaft");
    if at_begin { line.first().expect("a piece").start() } else { line.last().expect("a piece").end() }
}

fn off_segment(p: Point, a: Point, b: Point) -> f64 {
    let ab = b - a;
    let len = ab.hypot2();
    if len <= 0.0 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn paths_match(a: &BezPath, b: &BezPath, tol: f64) -> bool {
    if a.elements().len() != b.elements().len() {
        return false;
    }
    a.elements().iter().zip(b.elements()).all(|(a, b)| match (a, b) {
        (PathEl::MoveTo(p), PathEl::MoveTo(q)) | (PathEl::LineTo(p), PathEl::LineTo(q)) => p.distance(*q) <= tol,
        (PathEl::QuadTo(c, p), PathEl::QuadTo(d, q)) => c.distance(*d) <= tol && p.distance(*q) <= tol,
        (PathEl::CurveTo(c, p, r), PathEl::CurveTo(d, q, s)) => c.distance(*d) <= tol && p.distance(*q) <= tol && r.distance(*s) <= tol,
        (PathEl::ClosePath, PathEl::ClosePath) => true,
        _ => false,
    })
}

#[test]
fn an_odg_mark_points_from_where_its_line_is_cut_to_its_end_and_not_along_the_last_piece() {
    let connector = path_mm(&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (21.0, 20.0)]);
    let five_mm = 5.0 * MM;
    let s = five_mm / 1.65;
    let weight = s - SIZE_BASE[2];
    let (tip, cut) = (Point::new(21.0 * MM, 20.0 * MM), Point::new(20.0 * MM, 16.0 * MM));
    let want = (cut - tip).normalize();
    // The end, with a custom arrow of 5 mm and with the solid head whose stop is 5 mm.
    let custom = plan_along_the_path(&connector, &custom_request(arrow(five_mm), false), false).ends.expect("a custom end");
    let base = base_centre(&custom.fill_even_odd, tip);
    let got = (base - tip).normalize();
    assert!((got - want).hypot() < 1.0e-9, "the custom end's way back: got {got:?}, want {want:?}");
    assert!((base.distance(tip) - five_mm).abs() < 1.0e-9, "the custom end is 5 mm long: {}", base.distance(tip));
    let line_end = shaft_end(&custom.shaft, false);
    assert!(line_end.distance(cut) < 1.0e-9, "the line stops at the cut: {line_end:?} against {cut:?}");
    assert!(off_segment(line_end, tip, base) < 1.0e-9, "the line's end lies on the mark's axis: {line_end:?}");
    let head = marked_along(&connector, 4, false, 2, weight, false);
    let head_base = base_centre(&head.fill, tip);
    let head_got = (head_base - tip).normalize();
    assert!((head_got - want).hypot() < 1.0e-9, "the built-in head's way back: got {head_got:?}, want {want:?}");
    assert!(shaft_end(&head.shaft, false).distance(cut) < 1.0e-9, "the built-in head's line stops at the cut");
    // The same connector at its begin.
    let reversed = path_mm(&[(21.0, 20.0), (20.0, 20.0), (20.0, 0.0), (0.0, 0.0)]);
    let begin_tip = Point::new(21.0 * MM, 20.0 * MM);
    let want = (cut - begin_tip).normalize();
    let custom = plan_along_the_path(&reversed, &custom_request(arrow(five_mm), true), false).ends.expect("a custom end");
    let base = base_centre(&custom.fill_even_odd, begin_tip);
    let got = (base - begin_tip).normalize();
    assert!((got - want).hypot() < 1.0e-9, "the custom end at the begin: got {got:?}, want {want:?}");
    let line_begin = shaft_end(&custom.shaft, true);
    assert!(line_begin.distance(cut) < 1.0e-9, "the line begins at the cut: {line_begin:?} against {cut:?}");
    assert!(off_segment(line_begin, begin_tip, base) < 1.0e-9, "the line's begin lies on the mark's axis");
    let head = marked_along(&reversed, 4, true, 2, weight, false);
    let head_base = base_centre(&head.fill, begin_tip);
    let head_got = (head_base - begin_tip).normalize();
    assert!((head_got - want).hypot() < 1.0e-9, "the built-in head at the begin: got {head_got:?}, want {want:?}");
    assert!(shaft_end(&head.shaft, true).distance(cut) < 1.0e-9, "the built-in head's line begins at the cut");
}

#[test]
fn an_odg_line_shorter_than_its_mark_takes_its_other_end_for_the_direction() {
    let line = path_mm(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]);
    let five_mm = 5.0 * MM;
    let weight = five_mm / 1.65 - SIZE_BASE[2];
    let begin = Point::new(0.0, 0.0);
    let end = Point::new(1.0 * MM, 1.0 * MM);
    // At the end, the other end is the begin.
    let want = (begin - end).normalize();
    let custom = plan_along_the_path(&line, &custom_request(arrow(five_mm), false), false).ends.expect("a custom end");
    let got = (base_centre(&custom.fill_even_odd, end) - end).normalize();
    assert!((got - want).hypot() < 1.0e-9, "the custom end: got {got:?}, want {want:?}");
    let head = marked_along(&line, 4, false, 2, weight, false);
    let got = (base_centre(&head.fill, end) - end).normalize();
    assert!((got - want).hypot() < 1.0e-9, "the built-in head: got {got:?}, want {want:?}");
    // At the begin, the other end is the end.
    let want = (end - begin).normalize();
    let custom = plan_along_the_path(&line, &custom_request(arrow(five_mm), true), false).ends.expect("a custom end");
    let got = (base_centre(&custom.fill_even_odd, begin) - begin).normalize();
    assert!((got - want).hypot() < 1.0e-9, "the custom end at the begin: got {got:?}, want {want:?}");
    let head = marked_along(&line, 4, true, 2, weight, false);
    let got = (base_centre(&head.fill, begin) - begin).normalize();
    assert!((got - want).hypot() < 1.0e-9, "the built-in head at the begin: got {got:?}, want {want:?}");
}

#[test]
fn an_odg_line_keeps_a_mark_on_a_last_piece_longer_than_it_and_another_drawing_keeps_the_last_piece() {
    let long = path_mm(&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0)]);
    let five_mm = 5.0 * MM;
    let request = custom_request(arrow(five_mm), false);
    let along = plan_along_the_path(&long, &request, false).ends.expect("a custom end");
    let plain = plan(&long, &request, false).ends.expect("a custom end");
    assert!(paths_match(&along.fill_even_odd, &plain.fill_even_odd, 1.0e-9), "the custom end is as before");
    assert!(paths_match(&along.shaft, &plain.shaft, 1.0e-9), "the cut line is as before");
    let weight = five_mm / 1.65 - SIZE_BASE[2];
    let along = marked_along(&long, 4, false, 2, weight, false);
    let plain = plan(&long, &head_request(4, false, 2, weight, false), false).ends.expect("a mark is drawn");
    assert!(paths_match(&along.fill, &plain.fill, 1.0e-9), "the built-in head is as before");
    assert!(paths_match(&along.shaft, &plain.shaft, 1.0e-9), "its cut line is as before");
    // Another drawing still cuts nothing from the short last piece and turns the mark along it.
    let short = path_mm(&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (21.0, 20.0)]);
    let plain = plan(&short, &custom_request(arrow(five_mm), false), false).ends.expect("a custom end");
    let tip = Point::new(21.0 * MM, 20.0 * MM);
    let got = (base_centre(&plain.fill_even_odd, tip) - tip).normalize();
    assert!((got - Vec2::new(-1.0, 0.0)).hypot() < 1.0e-9, "the mark stays along the last piece: {got:?}");
    let drawn: f64 = subpaths(&plain.shaft).iter().flatten().map(|seg| seg.arclen(1.0e-9)).sum();
    assert!((drawn - 41.0 * MM).abs() < 1.0e-9, "the line is drawn whole: {drawn}");
}

#[test]
fn an_odg_mark_on_a_curve_points_from_where_the_cut_reaches_to_the_tip() {
    let radius = 5.0 * MM;
    let arc = kurbo::Arc::new(Point::new(0.0, 0.0), (radius, radius), 0.0, 2.0, 0.0);
    let path = arc.to_path(1.0e-10);
    let tip = Point::new(radius, 0.0);
    let cut = Point::new(radius * 1.0_f64.cos(), radius * 1.0_f64.sin());
    let want = (cut - tip).normalize();
    let five_mm = 5.0 * MM;
    let custom = plan_along_the_path(&path, &custom_request(arrow(five_mm), true), false).ends.expect("a custom end");
    let base = base_centre(&custom.fill_even_odd, tip);
    let got = (base - tip).normalize();
    assert!((got - want).hypot() < 1.0e-3, "the custom end on a curve: got {got:?}, want {want:?}");
    let line_begin = shaft_end(&custom.shaft, true);
    assert!(line_begin.distance(cut) < 1.0e-4, "the curve is cut 5 mm along it: {line_begin:?} against {cut:?}");
    assert!(off_segment(line_begin, tip, base) < 1.0e-4, "the curve's end lies on the mark's axis: {line_begin:?}");
    let weight = five_mm / 1.65 - SIZE_BASE[2];
    let head = marked_along(&path, 4, true, 2, weight, false);
    let head_base = base_centre(&head.fill, tip);
    let got = (head_base - tip).normalize();
    assert!((got - want).hypot() < 1.0e-3, "the built-in head on a curve: got {got:?}, want {want:?}");
    assert!(shaft_end(&head.shaft, true).distance(cut) < 1.0e-4, "the head's curve is cut 5 mm along it");
}
