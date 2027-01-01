//! The end on a box: draw.io's rectangle perimeter.
//!
//! Adapted from draw.io's `mxPerimeter.RectanglePerimeter` (`src/main/webapp/mxgraph/src/view/mxPerimeter.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::read::geom::Pt;

/// The end on a box of `w` by `h` px at the origin for the aim `aim`: where the line from the aim to the middle leaves the box, or, `in_line`, the point of the box on the level or
/// upright line through the aim. An aim at the middle gives the middle of the right side.
pub(super) fn rectangle(w: f64, h: f64, aim: Pt, in_line: bool) -> Pt {
    let (cx, cy) = (w * 0.5, h * 0.5);
    let alpha = (aim.y - cy).atan2(aim.x - cx);
    let beta = FRAC_PI_2 - alpha;
    let corner = h.atan2(w);
    let mut at = if alpha < -PI + corner || alpha > PI - corner {
        Pt { x: 0.0, y: cy - w * alpha.tan() / 2.0 }
    } else if alpha < -corner {
        Pt { x: cx - h * beta.tan() / 2.0, y: 0.0 }
    } else if alpha < corner {
        Pt { x: w, y: cy + w * alpha.tan() / 2.0 }
    } else {
        Pt { x: cx + h * beta.tan() / 2.0, y: h }
    };
    if in_line {
        if aim.x >= 0.0 && aim.x <= w {
            at.x = aim.x;
        } else if aim.y >= 0.0 && aim.y <= h {
            at.y = aim.y;
        }
        if aim.x < 0.0 {
            at.x = 0.0;
        } else if aim.x > w {
            at.x = w;
        }
        if aim.y < 0.0 {
            at.y = 0.0;
        } else if aim.y > h {
            at.y = h;
        }
    }
    at
}
