//! The end on the middle line of a box: draw.io's backbone perimeter.
//!
//! Adapted from draw.io's `mxPerimeter.BackbonePerimeter` (`src/main/webapp/js/grapheditor/Shapes.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use super::Outline;
use crate::read::geom::Pt;
use crate::style::keys::parse_decimal;
use crate::style::{Direction, Key, Style};

/// How far a middle line's end is kept from the line's own width, in px.
const PIXEL: f64 = 1.0;

/// The outline that `backbonePerimeter` names.
pub(super) fn backbone(style: &Style) -> Outline {
    let mut off = style.num(Key::StrokeWidth).unwrap_or(1.0) * 0.5 - PIXEL;
    if let Some(size) = style.own_value("backboneSize").and_then(parse_decimal) {
        off += size * 0.5 - PIXEL;
    }
    Outline::Backbone { upright: matches!(style.direction(), Direction::North | Direction::South), off }
}

/// The end on the middle line of a box of `w` by `h` px for the aim `aim`: the point of the line nearest to the aim, moved to the side of the aim by `off`.
pub(super) fn end(w: f64, h: f64, (upright, off): (bool, f64), aim: Pt) -> Pt {
    let (cx, cy) = (w * 0.5, h * 0.5);
    let aside = |before: bool| if before { -(off + PIXEL) } else { off };
    if upright { Pt { x: cx + aside(aim.x < cx), y: aim.y.max(0.0).min(h) } } else { Pt { x: aim.x.max(0.0).min(w), y: cy + aside(aim.y < cy) } }
}
