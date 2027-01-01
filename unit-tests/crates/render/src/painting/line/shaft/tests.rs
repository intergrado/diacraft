use std::f64::consts::PI;

use kurbo::Shape as _;

use super::*;

/// A compound line of `kind` bands 0.3 inch wide in all with this dash list and cap, on a path `length` long.
fn compound(kind: u8, pattern: i64, cap: u8, length: f64) -> Shaft {
    let widths = Widths::of(0.3, 0.0);
    Shaft { plan: dash::plan(widths, pattern, cap, length, 100.0), bands: dash::bands(kind, widths.drawn), length }
}

/// A line of two bands 0.3 inch wide in all with this dash list and cap, on a path `length` long.
fn double(pattern: i64, cap: u8, length: f64) -> Shaft {
    compound(1, pattern, cap, length)
}

fn along_x(length: f64) -> BezPath {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((length, 0.0));
    path
}

/// The area of the disc of radius `r` within `half` of a line through its middle.
fn slit(r: f64, half: f64) -> f64 {
    2.0 * (half * (r * r - half * half).sqrt() + r * r * (half / r).asin())
}

#[test]
fn a_dash_with_round_ends_is_its_bands_and_the_disc_of_the_whole_width_less_the_gap() {
    // A mark of 2.1 inches on a path of 2: one mark, cut at the path's end. What each piece encloses is counted with its sign, so pieces that wind against one another, or lie over one another,
    // give another area.
    let shaft = double(2, 0, 2.0);
    let drawn = shaft.bands_along(&along_x(2.0), 1.0e-4);
    let [(path, None)] = drawn.as_slice() else { panic!("one path to fill: {} of them", drawn.len()) };
    let expected = 2.0 * 0.1 * 2.0 + PI * 0.15 * 0.15 - slit(0.15, 0.05);
    assert!((path.area() - expected).abs() < 5.0e-5, "{} for {expected}", path.area());
    let bounds = path.bounding_box();
    let edge = (0.15f64 * 0.15 - 0.05 * 0.05).sqrt();
    assert!((bounds.x0 + edge).abs() < 1.0e-4 && (bounds.x1 - 2.0 - edge).abs() < 1.0e-4, "{bounds:?}");
    assert!((bounds.y0 + 0.15).abs() < 1.0e-4 && (bounds.y1 - 0.15).abs() < 1.0e-4, "{bounds:?}");
}

#[test]
fn a_solid_line_a_flat_cap_and_a_square_cap_are_strokes_of_each_band() {
    for (pattern, cap) in [(2, 1), (2, 2)] {
        let drawn = double(pattern, cap, 3.0).bands_along(&along_x(3.0), 1.0e-3);
        assert_eq!(drawn.len(), 2, "pattern {pattern}, cap {cap}");
        for (_, pen) in &drawn {
            let pen = pen.as_ref().expect("a stroke");
            assert!((pen.width - 0.1).abs() < 1.0e-12 && pen.dash_pattern.is_empty() == (pattern == 1), "pattern {pattern}, cap {cap}: {pen:?}");
        }
    }
    // A flat cap keeps the bands as two strokes. A round cap makes the bands and the two half discs one path to fill.
    let flat = double(1, 1, 3.0).bands_along(&along_x(3.0), 1.0e-3);
    assert_eq!(flat.len(), 2);
    assert!(flat.iter().all(|(_, pen)| pen.as_ref().is_some_and(|pen| pen.start_cap == Cap::Butt && pen.end_cap == Cap::Butt)));
    let round = double(1, 0, 3.0).bands_along(&along_x(3.0), 1.0e-3);
    let [(whole, None)] = round.as_slice() else { panic!("one path to fill: {round:?}") };
    let bounds = whole.bounding_box();
    assert!((bounds.x0 + 0.15).abs() < 1.0e-3 && (bounds.x1 - 3.15).abs() < 1.0e-3, "{bounds:?}");
}

#[test]
fn square_cap_bands_end_half_the_full_weight_past_the_ends() {
    let path = along_x(3.0);
    let half = 0.15;
    for kind in 1..=4 {
        let shaft = compound(kind, 1, 2, 3.0);
        let drawn = shaft.bands_along(&path, 1.0e-3);
        assert_eq!(drawn.len(), shaft.bands.len(), "type {kind}");
        for (band, pen) in &drawn {
            let bounds = band.bounding_box();
            assert!((bounds.x0 + half).abs() < 1.0e-9, "type {kind}: starts at {} not {}", bounds.x0, -half);
            assert!((bounds.x1 - 3.0 - half).abs() < 1.0e-9, "type {kind}: ends at {} not {}", bounds.x1, 3.0 + half);
            assert!(pen.as_ref().is_some_and(|pen| pen.start_cap == Cap::Butt && pen.end_cap == Cap::Butt), "type {kind}: the band ends flat");
        }
    }
}

#[test]
fn flat_caps_and_dashed_lines_keep_the_paths_they_had() {
    let old_band_paths = |shaft: &Shaft, path: &BezPath, tolerance: f64| {
        let pen = &shaft.plan.stroke;
        shaft
            .bands
            .iter()
            .map(|band| (dash::offset_path(path, band.offset, tolerance), Some(Stroke { width: band.width, ..pen.clone() })))
            .filter(|(path, _)| !path.is_empty())
            .collect::<Vec<_>>()
    };
    let mut bend = BezPath::new();
    bend.move_to((0.0, 0.0));
    bend.curve_to((1.0, 1.0), (3.0, 1.0), (4.0, 0.0));
    let mut corner = BezPath::new();
    corner.move_to((0.0, 0.0));
    corner.line_to((3.0, 0.0));
    corner.line_to((3.0, 3.0));
    let cases = [("line", along_x(3.0)), ("corner", corner), ("curve", bend)];
    for (name, path) in &cases {
        let tolerance = 1.0e-3;
        let flat = double(1, 1, 3.0);
        assert_eq!(flat.bands_along(path, tolerance), old_band_paths(&flat, path, tolerance), "{name}: flat cap");
        for cap in [0_u8, 1, 2] {
            let shaft = double(2, cap, 4.0);
            let drawn = shaft.bands_along(path, tolerance);
            let expected = if cap == 0 {
                let path = shaft.round_dashes(path, tolerance);
                if path.is_empty() { Vec::new() } else { vec![(path, None)] }
            } else {
                old_band_paths(&shaft, path, tolerance)
            };
            assert_eq!(drawn, expected, "{name}: cap {cap} with a dash pattern");
        }
    }
}

#[test]
fn more_dashes_than_are_outlined_are_dashed_band_by_band() {
    // 2,046 marks and gaps in each of two bands are the most beside the two pieces of the path in each: a period of 3.6 inches for pattern 2 (a mark and a gap) on 0.3 inch.
    let most = 3.6 * 1_023.0;
    for (length, strokes) in [(most - 1.0, false), (most + 1.0, true)] {
        let shaft = double(2, 0, length);
        assert_eq!(shaft.dash_work() + 4 > MAX_ROUND_BAND_DASHES * WORK_PER_DASH, strokes, "{length}: {}", shaft.dash_work());
        assert_eq!(shaft.bands_along(&along_x(length), 1.0e-3).iter().all(|(_, pen)| pen.is_some()), strokes, "{length} inches");
    }
}

#[test]
fn a_path_of_thousands_of_short_runs_is_not_outlined_dash_by_dash() {
    // The dashes begin again on each run, so 3,000 runs of a hundredth of an inch are 3,000 dashes in each band where their length together gives nine.
    let runs = |n: u32| {
        let mut path = BezPath::new();
        for k in 0..n {
            path.move_to((f64::from(k), 0.0));
            path.line_to((f64::from(k) + 0.01, 0.0));
        }
        path
    };
    let strokes = |n: u32| double(2, 0, f64::from(n) * 0.01).bands_along(&runs(n), 1.0e-3).iter().all(|(_, pen)| pen.is_some());
    assert!(!strokes(500), "2,000 pieces of path in two bands");
    assert!(strokes(3_000), "12,000 of them");
}

#[test]
fn a_path_of_no_length_or_of_no_number_has_no_dashes() {
    let point = |x: f64| {
        let mut path = BezPath::new();
        path.move_to((x, 1.0));
        path.line_to((x, 1.0));
        path
    };
    assert!(double(2, 0, 0.0).bands_along(&point(1.0), 1.0e-3).is_empty());
    assert!(tips(&[PathEl::MoveTo(Point::new(1.0, 1.0)), PathEl::LineTo(Point::new(1.0, 1.0))]).is_none());
    assert!(tips(&[]).is_none());
}

#[test]
fn the_ways_out_of_a_dash_are_those_of_its_ends() {
    // Up, then round to the right: out at the start is down, out at the end is right.
    let dash = [
        PathEl::MoveTo(Point::new(0.0, 0.0)),
        PathEl::LineTo(Point::new(0.0, 1.0)),
        PathEl::CurveTo(Point::new(0.0, 2.0), Point::new(0.0, 2.0), Point::new(3.0, 2.0)),
    ];
    let [(start, down), (end, right)] = tips(&dash).expect("it has a direction");
    assert_eq!((start, end), (Point::new(0.0, 0.0), Point::new(3.0, 2.0)));
    assert!((down - Vec2::new(0.0, -1.0)).hypot() < 1.0e-12, "{down:?}");
    assert!((right - Vec2::new(1.0, 0.0)).hypot() < 1.0e-12, "{right:?}");
}
