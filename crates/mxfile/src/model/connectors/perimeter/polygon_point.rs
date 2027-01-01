//! The end on a polygon: draw.io's way of crossing the outline with a line.
//!
//! Adapted from draw.io's `mxUtils.intersection` and `mxUtils.getPerimeterPoint` (`src/main/webapp/mxgraph/src/util/mxUtils.js`) and `getOutlinePerimeterPoint`
//! (`src/main/webapp/js/grapheditor/Shapes.js`), commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG:
//! see `NOTICE` and `docs/provenance.md`.

use crate::read::geom::{Pt, Rect};

/// What rounding may miss a segment's end by and still count.
const ROUNDING: f64 = 0.000001;

/// Where the segment from `a.0` to `a.1` crosses the segment from `b.0` to `b.1`; `None` when they do not meet, and for parallel ones.
pub(super) fn segments_meet((p0, p1): (Pt, Pt), (p2, p3): (Pt, Pt)) -> Option<Pt> {
    let denom = (p3.y - p2.y) * (p1.x - p0.x) - (p3.x - p2.x) * (p1.y - p0.y);
    let first = ((p3.x - p2.x) * (p0.y - p2.y) - (p3.y - p2.y) * (p0.x - p2.x)) / denom;
    let second = ((p1.x - p0.x) * (p0.y - p2.y) - (p1.y - p0.y) * (p0.x - p2.x)) / denom;
    let within = -ROUNDING..=1.0 + ROUNDING;
    (within.contains(&first) && within.contains(&second)).then_some(Pt { x: p0.x + first * (p1.x - p0.x), y: p0.y + first * (p1.y - p0.y) })
}

/// Of the places where the line from `from` to `aim` crosses a side of the closed polygon `corners`, the one nearest to the aim.
fn crossing_nearest(corners: &[Pt], from: Pt, aim: Pt) -> Option<Pt> {
    let next = corners.iter().cycle().skip(1);
    let far = |p: &Pt| (aim.x - p.x).powi(2) + (aim.y - p.y).powi(2);
    corners.iter().zip(next).filter_map(|(&a, &b)| segments_meet((a, b), (from, aim))).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// The end on the closed polygon `corners` about `centre` for the aim `aim`, `range` being the box the level and upright lines are measured in. In line, the upright line through the
/// aim is taken when it is within the width of the range, and else the level one; a miss goes on from the far side of the range, and then to the line to the centre.
pub(super) fn outline_point(corners: &[Pt], centre: Pt, range: Rect, aim: Pt, in_line: bool) -> Option<Pt> {
    let mut found = None;
    if in_line {
        let mut from = centre;
        if aim.x < range.x || aim.x > range.x + range.width {
            from.y = aim.y;
            found = crossing_nearest(corners, from, aim);
            if found.is_none() {
                from.x = if aim.x > from.x { range.x - 1.0 } else { range.x + range.width + 1.0 };
                found = crossing_nearest(corners, from, aim);
            }
        } else {
            from.x = aim.x;
            found = crossing_nearest(corners, from, aim);
            if found.is_none() && (aim.y < range.y || aim.y > range.y + range.height) {
                from.y = if aim.y > from.y { range.y - 1.0 } else { range.y + range.height + 1.0 };
                found = crossing_nearest(corners, from, aim);
            }
        }
    }
    found.or_else(|| crossing_nearest(corners, centre, aim))
}
