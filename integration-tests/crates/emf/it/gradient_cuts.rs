//! A see-through gradient is bands of solid colour, each a see-through fill. A band never lies over another band of its own
//! gradient, so none is cut against them, and the picture's booleans are left for what does lie under it. The cost is held to
//! a count of booleans (`diacraft_emf::test_support::work`), never to a time.

use diacraft_color::Rgba;
use diacraft_emf::test_support::work;
use diacraft_emf::{EmfTarget, limits};
use diacraft_metafile::{Drawn, Paint as MPaint, Picture, Seg};
use diacraft_render::{Gradient, GradientKind, GradientStop, Paint, Target};
use kurbo::{Affine, BezPath, Cap, Join, ParamCurve, ParamCurveArclen, PathSeg, Point, Shape as _, Stroke, Vec2};

use crate::support::{line, poly, read, target};

/// The stops of the see-through gradients here: red at alpha 200, yellow at 120 and blue at 60.
const STOPS: [(f64, [u8; 4]); 3] = [(0.0, [255, 0, 0, 200]), (0.5, [255, 255, 0, 120]), (1.0, [0, 0, 255, 60])];
/// The bands of a gradient of [`STOPS`]: 64 between two stops.
const BANDS: u64 = 128;
const WHITE: [u8; 3] = [255, 255, 255];
const ORANGE: [u8; 3] = [255, 145, 0];

fn radial(center: Point, radius: f64) -> Paint {
    let stops = STOPS.iter().map(|&(offset, [r, g, b, a])| GradientStop { offset, color: Rgba { r, g, b, a } }).collect();
    Paint::Gradient(Gradient { kind: GradientKind::Radial { center, radius }, stops })
}

/// The colour of [`STOPS`] at `t`, mixed over `under` as the writer mixes (straight bytes).
fn expected(t: f64, under: [u8; 3]) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let (a, b) = if t < 0.5 { (STOPS[0], STOPS[1]) } else { (STOPS[1], STOPS[2]) };
    let f = (t - a.0) / (b.0 - a.0);
    let at = |k: usize| f64::from(a.1[k]) + (f64::from(b.1[k]) - f64::from(a.1[k])) * f;
    let alpha = at(3);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a mix of bytes is a byte")]
    let mixed = |k: usize| ((alpha * at(k) + (255.0 - alpha) * f64::from(under[k])) / 255.0).round() as u8;
    [mixed(0), mixed(1), mixed(2)]
}

/// The reader's path of `segs`, in its pixels.
fn to_path(segs: &[Seg]) -> BezPath {
    let at = |p: &[f32; 2]| Point::new(f64::from(p[0]), f64::from(p[1]));
    let mut out = BezPath::new();
    for s in segs {
        match s {
            Seg::Move(p) => out.move_to(at(p)),
            Seg::Line(p) => out.line_to(at(p)),
            Seg::Cubic(a, b, p) => out.curve_to(at(a), at(b), at(p)),
            Seg::Close => out.close_path(),
        }
    }
    out
}

/// The colour of the last solid fill of the file that holds the paper point `p`, on an area `high` inches high.
fn colour_at(pic: &Picture, p: Point, high: f64) -> [u8; 3] {
    let px = Point::new(p.x * 96.0, (high - p.y) * 96.0);
    for item in pic.items.iter().rev() {
        let Drawn::Path(path) = &item.drawn else { continue };
        let Some(fill) = &path.fill else { continue };
        let MPaint::Solid(c) = fill.paint else { continue };
        let winding = to_path(&path.path.segs).winding(px);
        let inside = if fill.even_odd { winding % 2 != 0 } else { winding != 0 };
        if inside {
            return [c[0], c[1], c[2]];
        }
    }
    panic!("no fill holds {p:?}");
}

#[track_caller]
fn assert_colour(pic: &Picture, p: Point, high: f64, t: f64, under: [u8; 3]) {
    let (got, want) = (colour_at(pic, p, high), expected(t, under));
    let off = got.iter().zip(want).map(|(a, b)| a.abs_diff(b)).max().unwrap_or(0);
    assert!(off <= 4, "at {p:?}, t {t:.3}: {got:?}, not {want:?}");
}

/// The line of the timing: an S of about 11 inches in 40 dashes, 3 points wide, with round ends and joins.
fn dashed_curve() -> (BezPath, Stroke) {
    let mut p = BezPath::new();
    p.move_to((1.0, 4.25));
    p.curve_to((3.7, 6.25), (7.3, 2.25), (10.0, 4.25));
    let len: f64 = p.segments().map(|s| s.arclen(1.0e-6)).sum();
    let period = len / 40.0;
    let stroke = Stroke::new(3.0 / 72.0).with_caps(Cap::Round).with_join(Join::Round).with_dashes(0.0, [period * 0.6, period * 0.4]);
    (p, stroke)
}

#[test]
fn a_dashed_line_s_see_through_gradient_is_cut_over_nothing_of_its_own() {
    let (path, stroke) = dashed_curve();
    let center = Point::new(5.5, 4.25);
    let mut t = target(11.0, 8.5);
    work::reset();
    t.stroke_with_paint_transform(&path, &stroke, &radial(center, 4.6), Affine::IDENTITY);
    assert_eq!(work::cuts(), 0, "the bands are disjoint, and nothing lies under the line");
    let pic = read(&t.finish().unwrap());
    let PathSeg::Cubic(curve) = path.segments().next().unwrap() else { panic!("the path is one curve") };
    let len = curve.arclen(1.0e-6);
    let period = len / 40.0;
    for dash in 0..40 {
        let at = curve.inv_arclen((f64::from(dash) + 0.3) * period, 1.0e-6);
        let p = curve.eval(at);
        assert_colour(&pic, p, 8.5, p.distance(center) / 4.6, WHITE);
    }
}

/// Ten points about `c`, alternately `outer` and `inner` inches from it.
fn star(c: Point, outer: f64, inner: f64) -> BezPath {
    let points: Vec<(f64, f64)> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { outer } else { inner };
            let a = std::f64::consts::PI * f64::from(i) / 5.0 - std::f64::consts::FRAC_PI_2;
            let q = c + Vec2::new(a.cos(), a.sin()) * r;
            (q.x, q.y)
        })
        .collect();
    poly(&points, true)
}

#[test]
fn a_star_and_a_circle_of_a_see_through_gradient_are_cut_over_nothing_of_their_own() {
    let (left, right) = (Point::new(3.0, 4.25), Point::new(8.0, 4.25));
    let mut t = target(11.0, 8.5);
    work::reset();
    t.fill(&star(left, 2.0, 0.85), &radial(left, 2.2), false);
    t.fill(&kurbo::Circle::new(right, 2.0).to_path(0.001), &radial(right, 2.2), false);
    // The star's bands lie under no band of the circle: the two are five inches apart.
    assert_eq!(work::cuts(), 0, "the bands are disjoint, and nothing lies under either shape");
    let pic = read(&t.finish().unwrap());
    for (center, angle, radius) in [(left, -90.0f64, 2.0), (left, 126.0, 2.0), (right, 30.0, 2.0), (right, 200.0, 2.0)] {
        for step in [0.05, 0.3, 0.55, 0.8] {
            let p = center + Vec2::from_angle(angle.to_radians()) * (radius * step);
            assert_colour(&pic, p, 8.5, p.distance(center) / 2.2, WHITE);
        }
    }
}

/// A see-through gradient over an opaque triangle: the triangle is under every band, out to the last.
#[test]
fn a_see_through_gradient_over_a_shape_is_mixed_over_it_at_every_band() {
    let center = Point::new(2.0, 2.0);
    let mut t = target(4.0, 4.0);
    t.fill(&poly(&[(0.0, -3.0), (8.0, 2.0), (0.0, 7.0)], true), &Paint::Solid(Rgba { r: 255, g: 145, b: 0, a: 255 }), false);
    work::reset();
    t.fill(&kurbo::Circle::new(center, 1.5).to_path(0.001), &radial(center, 1.5), false);
    // The box reaches past the last stop, which is one band more: an intersection and a difference for each.
    assert!(work::cuts() <= 2 * (BANDS + 1), "{} booleans for {BANDS} bands and the end over one shape", work::cuts());
    let pic = read(&t.finish().unwrap());
    for step in [0.05, 0.2, 0.45, 0.6, 0.8, 0.95] {
        let p = center + Vec2::from_angle(30f64.to_radians()) * (1.5 * step);
        assert_colour(&pic, p, 4.0, step, ORANGE);
    }
}

/// The bands of one gradient never overlap, so those of an earlier gradient are still cut against: the second line is mixed over the first
/// where the two cross.
#[test]
fn a_second_see_through_gradient_line_is_mixed_over_the_first() {
    let center = Point::new(2.0, 2.0);
    let stroke = line(21.6, Cap::Round, Join::Round);
    let mut t = target(4.0, 4.0);
    for points in [[(0.5, 2.0), (3.5, 2.0)], [(2.0, 0.5), (2.0, 3.5)]] {
        t.stroke_with_paint_transform(&poly(&points, false), &stroke, &radial(center, 2.0), Affine::IDENTITY);
    }
    let pic = read(&t.finish().unwrap());
    let p = Point::new(2.04, 2.05);
    let at = p.distance(center) / 2.0;
    assert_colour(&pic, p, 4.0, at, expected(at, WHITE));
}

/// Where dashes of one line overlap, the area is one: the paint is mixed over what lies under it once.
#[test]
fn a_see_through_gradient_line_that_crosses_itself_is_mixed_once() {
    let center = Point::new(2.0, 2.0);
    let stroke = Stroke::new(0.3).with_caps(Cap::Round).with_join(Join::Round).with_dashes(0.0, [4.0, 0.2]);
    let path = poly(&[(1.0, 1.0), (3.0, 3.0), (3.0, 1.0), (1.0, 3.0)], false);
    let mut t = target(4.0, 4.0);
    t.stroke_with_paint_transform(&path, &stroke, &radial(center, 2.0), Affine::IDENTITY);
    let pic = read(&t.finish().unwrap());
    for p in [Point::new(2.0, 2.02), Point::new(1.5, 1.5), Point::new(1.5, 2.5)] {
        assert_colour(&pic, p, 4.0, p.distance(center) / 2.0, WHITE);
    }
}

/// A line of `n` see-through gradient lines that cross one another, past the picture's booleans.
fn crossing_lines(t: &mut EmfTarget, n: u32) {
    let stroke = line(14.4, Cap::Round, Join::Round);
    for i in 0..n {
        let a = std::f64::consts::PI * f64::from(i) / f64::from(n);
        let dir = Vec2::from_angle(a) * 1.8;
        let (from, to) = (Point::new(2.0, 2.0) - dir, Point::new(2.0, 2.0) + dir);
        t.stroke_with_paint_transform(&poly(&[(from.x, from.y), (to.x, to.y)], false), &stroke, &radial(Point::new(2.0, 2.0), 2.0), Affine::IDENTITY);
    }
}

#[test]
fn a_drawing_past_the_booleans_of_a_picture_is_still_a_picture() {
    let mut t = target(4.0, 4.0);
    work::reset();
    crossing_lines(&mut t, 24);
    assert!(work::cuts() <= u64::from(limits::MAX_CUTS), "{} booleans", work::cuts());
    assert!(work::cut_elements() <= limits::MAX_CUT_WORK, "{} elements", work::cut_elements());
    let pic = read(&t.finish().expect("a drawing past its booleans is written whole, never refused"));
    assert!(pic.items.len() > 24, "{} items", pic.items.len());
}
