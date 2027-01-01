//! The loop of a connector from a shape to itself (S-R65 point 5).
//!
//! Adapted from draw.io's `mxEdgeStyle.Loop` (`src/main/webapp/mxgraph/src/view/mxEdgeStyle.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use crate::read::geom::{Pt, Rect};
use crate::style::{Key, Style};

/// The side the loop stands on: `direction` of the connector, `west` with none, which puts the loop on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Right,
    Left,
    Top,
    Foot,
}

fn side(style: &Style) -> Side {
    match style.text(Key::Direction) {
        Some("north") => Side::Top,
        Some("south") => Side::Foot,
        Some("east") => Side::Left,
        _ => Side::Right,
    }
}

/// The two bends of a loop on the shape at `rect` (its box before its turn), its routing centre `centre`, with the first waypoint `way` and the measure `seg` (the `segment` of
/// the connector, else the page's grid). A waypoint within the box is not read.
pub(super) fn bends(style: &Style, rect: Rect, centre: Pt, way: Option<Pt>, seg: f64) -> [Pt; 2] {
    let side = side(style);
    let upright = matches!(side, Side::Top | Side::Foot);
    let (mut x, mut y, mut dx, mut dy) = (0.0, 0.0, 0.0, 0.0);
    if upright {
        (x, dx) = (centre.x, seg);
    } else {
        (y, dy) = (centre.y, seg);
    }
    let (right, foot) = (rect.x + rect.width, rect.y + rect.height);
    let way = way.filter(|p| !(rect.x <= p.x && right >= p.x && rect.y <= p.y && foot >= p.y));
    match way {
        Some(p) if p.x >= rect.x && p.x <= right => {
            x = centre.x;
            dx = (x - p.x).abs().max(dy);
            y = p.y;
            dy = 0.0;
        }
        Some(p) => {
            x = p.x;
            dy = (y - p.y).abs().max(dy);
        }
        None => match side {
            Side::Top => y = rect.y - 2.0 * dx,
            Side::Foot => y = foot + 2.0 * dx,
            Side::Left => x = rect.x - 2.0 * dy,
            Side::Right => x = right + 2.0 * dy,
        },
    }
    [Pt { x: x - dx, y: y - dy }, Pt { x: x + dx, y: y + dy }]
}
