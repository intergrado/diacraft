//! Where an end of a loop is on the page.

use super::{Outline, Xf, crossing};
use crate::read::geom::{Pt, clamp_px};

/// A turn or a side this small counts as none.
const NONE: f64 = 1.0e-12;

/// Where an end of a loop is on the page: on the right side, as the page has it, of the box of `xf`, or of the part of it `outline` is, as it is turned. The upper end is a quarter of
/// the height that box has on the page above its middle, and the `lower` one as far below it. On a stem the ends are the points nearest to those places of the whole box, or the places
/// themselves when both would be one point of it (a stem that lies level).
pub(in crate::model) fn loop_end(outline: &Outline, xf: Xf, lower: bool) -> Pt {
    let (centre, w, h) = match *outline {
        Outline::Part { x, y, w, h, .. } => (xf.to_page(Pt { x: x + w * 0.5, y: y + h * 0.5 }), w, h),
        _ => (xf.centre, xf.w, xf.h),
    };
    let (sin, cos) = xf.rotation.to_radians().sin_cos();
    let quarter = (w * sin.abs() + h * cos.abs()) * 0.25;
    let side = |down: f64| Pt { x: clamp_px(centre.x + right_side((w, h), (sin, cos), down)), y: clamp_px(centre.y + down) };
    let (above, below) = (side(-quarter), side(quarter));
    let at = if lower { below } else { above };
    if !matches!(outline, Outline::Stem { .. }) {
        return at;
    }
    let on_stem = |p: Pt| xf.to_page(crossing(outline, xf.w, xf.h, xf.to_local(p)));
    let (top, bottom) = (on_stem(above), on_stem(below));
    match (top.x - bottom.x).hypot(top.y - bottom.y) < 1.0 {
        true => at,
        false if lower => bottom,
        false => top,
    }
}

/// How far right of its middle a level line `down` px below the middle leaves a box of `w` by `h` px turned clockwise by the angle of `sin` and `cos`: where it meets the first of the
/// two pairs of sides.
fn right_side((w, h): (f64, f64), (sin, cos): (f64, f64), down: f64) -> f64 {
    // Along the box's own x and y a place `x` right of the middle is at `x * cos + down * sin` and `down * cos - x * sin`.
    let pair = |half: f64, along: f64, at: f64| (along.abs() > NONE).then(|| (half * along.signum() - at) / along);
    let ends = [pair(w * 0.5, cos, down * sin), pair(h * 0.5, -sin, down * cos)];
    ends.into_iter().flatten().reduce(f64::min).filter(|x| x.is_finite()).unwrap_or(0.0)
}
