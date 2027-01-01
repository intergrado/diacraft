//! The end on a triangle: draw.io's triangle perimeter.
//!
//! Adapted from draw.io's `mxPerimeter.TrianglePerimeter` (`src/main/webapp/mxgraph/src/view/mxPerimeter.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use std::f64::consts::PI;

use super::polygon_point::segments_meet;
use crate::read::geom::Pt;
use crate::style::Direction;

/// The corners of the triangle in a box of `w` by `h` px: the ends of the base and the tip, in draw.io's order.
fn corners(w: f64, h: f64, direction: Direction) -> [Pt; 3] {
    let p = |x: f64, y: f64| Pt { x, y };
    match direction {
        Direction::North => [p(0.0, h), p(w * 0.5, 0.0), p(w, h)],
        Direction::South => [p(0.0, 0.0), p(w * 0.5, h), p(w, 0.0)],
        Direction::West => [p(w, 0.0), p(0.0, h * 0.5), p(w, h)],
        Direction::East => [p(0.0, 0.0), p(w, h * 0.5), p(0.0, h)],
    }
}

/// The end on the triangle with its base opposite to the side that `direction` names, in a box of `w` by `h` px at the origin.
pub(super) fn triangle(w: f64, h: f64, direction: Direction, aim: Pt, in_line: bool) -> Pt {
    let upright = matches!(direction, Direction::North | Direction::South);
    let [start, tip, end] = corners(w, h, direction);
    let mut from = Pt { x: w * 0.5, y: h * 0.5 };
    let (dx, dy) = (aim.x - from.x, aim.y - from.y);
    let alpha = if upright { dx.atan2(dy) } else { dy.atan2(dx) };
    let spread = if upright { w.atan2(h) } else { h.atan2(w) };
    let base = match direction {
        Direction::North | Direction::West => alpha > -spread && alpha < spread,
        Direction::East | Direction::South => alpha < -PI + spread || alpha > PI - spread,
    };
    if base {
        let along_base = if upright { (start.x..=end.x).contains(&aim.x) } else { (start.y..=end.y).contains(&aim.y) };
        if in_line && along_base {
            return if upright { Pt { x: aim.x, y: start.y } } else { Pt { x: start.x, y: aim.y } };
        }
        return match direction {
            Direction::North => Pt { x: w * 0.5 + h * alpha.tan() / 2.0, y: h },
            Direction::South => Pt { x: w * 0.5 - h * alpha.tan() / 2.0, y: 0.0 },
            Direction::West => Pt { x: w, y: h * 0.5 + w * alpha.tan() / 2.0 },
            Direction::East => Pt { x: 0.0, y: h * 0.5 - w * alpha.tan() / 2.0 },
        };
    }
    if in_line {
        if aim.y >= 0.0 && aim.y <= h {
            from.x = if upright {
                from.x
            } else if direction == Direction::West {
                w
            } else {
                0.0
            };
            from.y = aim.y;
        } else if aim.x >= 0.0 && aim.x <= w {
            from.x = aim.x;
            from.y = if !upright {
                from.y
            } else if direction == Direction::North {
                h
            } else {
                0.0
            };
        }
    }
    let first = if (upright && aim.x <= w * 0.5) || (!upright && aim.y <= h * 0.5) { (start, tip) } else { (tip, end) };
    segments_meet((aim, from), first).unwrap_or(from)
}
