//! The place of a token on a line: a share of its length, on a straight, a bent and a curved one.

use super::point_at;
use crate::edit::geom::P;

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

/// How far `p` is from the line, the nearest of its pieces.
fn off_the_line(path: &[P], p: P) -> f64 {
    let pieces = path.iter().zip(path.iter().skip(1));
    pieces
        .map(|(a, b)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let squared = dx * dx + dy * dy;
            let t = if squared > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / squared).clamp(0.0, 1.0) } else { 0.0 };
            (a.0 + dx * t - p.0).hypot(a.1 + dy * t - p.1)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Two along, then one up, then two along again.
fn bent() -> Vec<P> {
    vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (4.0, 1.0)]
}

/// A quarter of a circle of radius 3, cut into pieces as a page draws a curve.
fn curved() -> Vec<P> {
    (0..=24).map(|step| f64::from(step) * std::f64::consts::FRAC_PI_2 / 24.0).map(|a| (3.0 * a.cos(), 3.0 * a.sin())).collect()
}

#[test]
fn the_start_the_half_and_the_end_of_a_bent_line_lie_on_it() {
    let path = bent();
    assert!(near(point_at(&path, 0.0).unwrap(), (0.0, 0.0)));
    assert!(near(point_at(&path, 1.0).unwrap(), (4.0, 1.0)));
    // Five in all, so the half is 2.5: a half up the upright piece.
    assert!(near(point_at(&path, 0.5).unwrap(), (2.0, 0.5)));
}

#[test]
fn a_token_on_a_curve_stays_on_the_curve() {
    let path = curved();
    for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let at = point_at(&path, share).unwrap();
        assert!(off_the_line(&path, at) < 1e-9, "{share}: {at:?}");
    }
    let half = point_at(&path, 0.5).unwrap();
    assert!((half.0 - half.1).abs() < 1e-9, "half way round a quarter circle: {half:?}");
    assert!(near(point_at(&path, 1.0).unwrap(), (path[24].0, path[24].1)));
}

#[test]
fn a_share_out_of_range_and_a_path_with_no_length_are_one_end_of_it() {
    let path = bent();
    for (share, at) in [(-1.0, (0.0, 0.0)), (2.0, (4.0, 1.0)), (f64::NAN, (0.0, 0.0))] {
        assert!(near(point_at(&path, share).unwrap(), at), "{share}");
    }
    assert_eq!(point_at(&[(5.0, 6.0), (5.0, 6.0)], 0.5), Some((5.0, 6.0)));
    assert_eq!(point_at(&[(5.0, 6.0)], 0.5), Some((5.0, 6.0)));
    assert_eq!(point_at(&[], 0.5), None);
}
