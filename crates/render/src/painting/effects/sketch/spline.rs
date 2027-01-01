//! The uniform cubic B-spline of a stroke of the pen, clamped, written as cubics.
//!
//! The points are the spline's control points: the curve passes near them and stays within their hull, starting at the first and ending at
//! the last.

use kurbo::{BezPath, Point};

/// The curve of the clamped spline of `points`, appended to `out`, whose pen is at the first point. Two points make a line, three
/// the quadratic curve written as a cubic.
pub(super) fn clamped(points: &[Point], out: &mut BezPath) {
    match *points {
        [] | [_] => {}
        [_, to] => out.line_to(to),
        [from, mid, to] => out.curve_to(from.lerp(mid, 2.0 / 3.0), to.lerp(mid, 2.0 / 3.0), to),
        _ => {
            let spans = points.len() - 3;
            for span in 0..spans {
                let [a, b] = [span as f64, (span + 1) as f64];
                let [c1, c2, to] = [[a, a, b], [a, b, b], [b, b, b]].map(|args| blossom(points, span, spans, args));
                // The end of the curve is the last point to the last digit, as the next stroke may start on it.
                let to = points.last().copied().filter(|_| span + 1 == spans).unwrap_or(to);
                out.curve_to(c1, c2, to);
            }
        }
    }
}

/// The value of span `span` of a clamped spline of `spans` spans at the three arguments `args` (de Boor, one argument a level): the
/// Bezier points of the span are its values at three equal or nearly equal ones.
fn blossom(points: &[Point], span: usize, spans: usize, args: [f64; 3]) -> Point {
    // Knot `i` of a clamped uniform cubic spline: 0 four times, 1, 2 and so on, `spans` four times.
    let knot = |i: usize| i.saturating_sub(3).min(spans) as f64;
    let at = |i: usize| points.get(span + i).copied().unwrap_or(Point::ZERO);
    let mut d = [at(0), at(1), at(2), at(3)];
    for (level, x) in (1..=3_usize).zip(args) {
        for j in (level..=3).rev() {
            let (low, high) = (knot(j + span), knot(j + span + 4 - level));
            let alpha = if high > low { (x - low) / (high - low) } else { 0.0 };
            if let (Some(&before), Some(&here)) = (d.get(j - 1), d.get(j))
                && let Some(slot) = d.get_mut(j)
            {
                *slot = before.lerp(here, alpha);
            }
        }
    }
    d[3]
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/spline/tests.rs"]
mod tests;
