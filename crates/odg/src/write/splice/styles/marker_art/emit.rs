//! A disc and a polygon as parts of a marker's path.

use super::IPt;

/// A circle of radius `r` about (`cx`, `cy`) as four cubic curves, from the top, running positive (the way the polygons run), or against that for a hole.
#[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss, reason = "a disc radius is a few hundred thousandths, exact in f64 and i64")]
pub(super) fn circle(cx: i64, cy: i64, r: i64, hole: bool) -> String {
    let k = (0.552_284_749_8 * r as f64).round() as i64;
    let (top, right, bottom, left) = ((cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy));
    let arc = |c1: IPt, c2: IPt, to: IPt| format!("C {} {} {} {} {} {}", c1.0, c1.1, c2.0, c2.1, to.0, to.1);
    let parts = if hole {
        [
            arc((cx - k, top.1), (left.0, cy - k), left),
            arc((left.0, cy + k), (cx - k, bottom.1), bottom),
            arc((cx + k, bottom.1), (right.0, cy + k), right),
            arc((right.0, cy - k), (cx + k, top.1), top),
        ]
    } else {
        [
            arc((cx + k, top.1), (right.0, cy - k), right),
            arc((right.0, cy + k), (cx + k, bottom.1), bottom),
            arc((cx - k, bottom.1), (left.0, cy + k), left),
            arc((left.0, cy - k), (cx - k, top.1), top),
        ]
    };
    format!("M {} {} {} Z", top.0, top.1, parts.join(" "))
}

/// A contour as `M x y L x y ... Z`.
pub(super) fn polygon(c: &[IPt], dx: i64, dy: i64) -> String {
    let mut out = String::new();
    for (k, p) in c.iter().enumerate() {
        out.push_str(if k == 0 { "M " } else { " L " });
        out.push_str(&format!("{} {}", p.0 - dx, p.1 - dy));
    }
    out.push_str(" Z");
    out
}
