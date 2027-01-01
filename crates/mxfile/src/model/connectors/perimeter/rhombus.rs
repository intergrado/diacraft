//! The end on a rhombus: draw.io's rhombus perimeter.
//!
//! Adapted from draw.io's `mxPerimeter.RhombusPerimeter` (`src/main/webapp/mxgraph/src/view/mxPerimeter.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use super::polygon_point::segments_meet;
use crate::read::geom::Pt;

/// The end on the rhombus through the middles of the sides of a box of `w` by `h` px at the origin; `None` when the line from the aim meets no side, as from a point inside.
pub(super) fn rhombus(w: f64, h: f64, aim: Pt, in_line: bool) -> Option<Pt> {
    let (cx, cy) = (w * 0.5, h * 0.5);
    let (px, py) = (aim.x, aim.y);
    if cx == px {
        return Some(Pt { x: cx, y: if cy > py { 0.0 } else { h } });
    } else if cy == py {
        return Some(Pt { x: if cx > px { 0.0 } else { w }, y: cy });
    }
    let mut to = Pt { x: cx, y: cy };
    if in_line {
        if px >= 0.0 && px <= w {
            to.x = px;
        } else if py >= 0.0 && py <= h {
            to.y = py;
        }
    }
    let top_or_bottom = Pt { x: cx, y: if py < cy { 0.0 } else { h } };
    let left_or_right = Pt { x: if px < cx { 0.0 } else { w }, y: cy };
    segments_meet((aim, to), (top_or_bottom, left_or_right))
}
