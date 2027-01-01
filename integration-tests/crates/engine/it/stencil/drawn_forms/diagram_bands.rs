//! The corner and the curves of the road and metro stencils, and the curve of a railway: bands as wide as the page draws them, with flat ends, round the middle lines that
//! the page gives. A road's band is a wide line, a metro curve's a filled outline.

use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};

use super::reading::{Dropped, drop_master};

const BANDS: [Band; 2] = [
    ("road-shapes.corner", 0.158_75, &[(0.0, 0.5), (0.5, 0.0), (-0.07, -0.07)], &[(0.3, 0.3), (0.5, 0.5)]),
    ("road-shapes.curve-1", 0.158_75, &[(0.0, 0.5), (0.1, 0.1), (0.5, 0.0)], &[(0.3, 0.3), (0.0, 0.0)]),
];

/// The metro curves, whose own line is off: filled bands 0.15 of the side wide, with the places inside and outside the band.
const FILLED_BANDS: [Filled; 2] = [
    (
        "metro-shapes.metro-curve-1",
        &[(0.0, 0.5), (0.065, 0.5), (0.1, 0.1), (0.5, -0.065)],
        &[(0.09, 0.5), (0.3, 0.3), (0.0, 0.0), (0.02, 1.03), (1.03, 0.02)],
    ),
    (
        "metro-shapes.metro-curve-2",
        &[(0.02, 0.94), (0.02, 1.06), (0.7, 0.7), (1.0, 0.02)],
        &[(0.02, 0.9), (0.02, 1.1), (0.1, 0.1), (-0.03, 1.0), (1.0, -0.03)],
    ),
];

/// A master, the width of its band as a share of its side, the places of the box that its band covers and the ones it does not.
type Band = (&'static str, f64, &'static [(f64, f64)], &'static [(f64, f64)]);

/// A master, the places of the box inside its band and the ones outside it.
type Filled = (&'static str, &'static [(f64, f64)], &'static [(f64, f64)]);

/// Whether the outlines of the drop close round `place`: a ray from it crosses them an odd number of times.
fn inside(d: &Dropped, (x, y): (f64, f64)) -> bool {
    let crossed =
        |pair: &[Point]| (pair[0].y > y) != (pair[1].y > y) && x < pair[0].x + (y - pair[0].y) / (pair[1].y - pair[0].y) * (pair[1].x - pair[0].x);
    d.pieces().iter().flat_map(|piece| piece.points.windows(2)).filter(|pair| crossed(pair)).count() % 2 == 1
}

#[test]
fn the_metro_curves_are_filled_bands_of_their_width_with_flat_ends() {
    let mut wrong = Vec::new();
    for (master, covered, empty) in FILLED_BANDS {
        let d = drop_master(master);
        wrong.extend(covered.iter().filter(|&&place| !inside(&d, place)).map(|place| format!("{master}: {place:?} is not covered")));
        wrong.extend(empty.iter().filter(|&&place| inside(&d, place)).map(|place| format!("{master}: {place:?} is covered")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How far `place` lies from the lines of the drop, as a share of the box, which is square.
fn from_lines(d: &Dropped, place: (f64, f64)) -> f64 {
    let target = Point::new(place.0, place.1);
    let pieces = d.pieces();
    let near = pieces.iter().flat_map(|piece| piece.points.windows(2)).filter(|pair| pair[1].distance(pair[0]) < 0.05);
    near.map(|pair| Line::new(pair[0], pair[1]).nearest(target, 1e-9).distance_sq.sqrt()).fold(f64::INFINITY, f64::min)
}

#[test]
fn the_road_corner_and_curve_are_wide_lines_with_flat_ends() {
    let mut wrong = Vec::new();
    for (master, width, covered, empty) in BANDS {
        let d = drop_master(master);
        let side = d.number(None, "Width");
        let drawn = d.number(None, "LineWeight") / side;
        if (drawn - width).abs() > 0.002 {
            wrong.push(format!("{master}: {drawn:.4} of the side wide, not {width}"));
        }
        if (d.number(None, "LineCap") - 1.0).abs() > 1e-9 {
            wrong.push(format!("{master}: ends that are not flat"));
        }
        for &place in covered {
            let off = from_lines(&d, place);
            // The outer corner of the L is its mitre, half a width out both ways from the corner of the middle line.
            let mitred = place.0 < 0.0 && place.1 < 0.0 && off <= width * std::f64::consts::FRAC_1_SQRT_2;
            if off > width / 2.0 + 0.002 && !mitred {
                wrong.push(format!("{master}: {place:?} is not covered, {off:.3} from the middle line"));
            }
        }
        for &place in empty {
            let off = from_lines(&d, place);
            if off < width / 2.0 {
                wrong.push(format!("{master}: {place:?} is covered, {off:.3} from the middle line"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_railway_curve_has_two_rails_round_the_lower_left_corner_and_five_ties_across_them() {
    let d = drop_master("transportation-shapes.railway-curve");
    let mut wrong = Vec::new();
    // Point 1 stands on the outer rail, points 2 and 3 between the rails.
    if from_lines(&d, (0.5, 1.002_198)) > 0.004 {
        wrong.push("point 1 is off the outer rail".to_owned());
    }
    for place in [(1.0, 0.0), (0.0, 1.0)] {
        if from_lines(&d, place) < 0.1 {
            wrong.push(format!("{place:?} is on a rail"));
        }
    }
    for degrees in [15.0_f64, 30.0, 45.0, 60.0, 75.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        for radius in [0.8, 1.0, 1.2] {
            let place = (radius * cos, radius * sin);
            if from_lines(&d, place) > 0.004 {
                wrong.push(format!("no tie at {degrees} degrees, radius {radius}"));
            }
        }
    }
    for radius in [0.88, 1.12] {
        let (sin, cos) = 7.0_f64.to_radians().sin_cos();
        if from_lines(&d, (radius * cos, radius * sin)) > 0.004 {
            wrong.push(format!("no rail of radius {radius}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
