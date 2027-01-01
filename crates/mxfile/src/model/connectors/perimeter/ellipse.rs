//! The end on an ellipse: draw.io's ellipse perimeter.
//!
//! Adapted from draw.io's `mxPerimeter.EllipsePerimeter` (`src/main/webapp/mxgraph/src/view/mxPerimeter.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use crate::read::geom::Pt;

/// The end on the ellipse of half-axes `rx` and `ry` about the middle of a box of `w` by `h` px at the origin. As draw.io does, the way from the middle to the aim is cut to whole px
/// on each axis first.
pub(super) fn ellipse(rx: f64, ry: f64, w: f64, h: f64, aim: Pt, in_line: bool) -> Pt {
    let (a, b) = (rx, ry);
    let (cx, cy) = (w * 0.5, h * 0.5);
    let (dx, dy) = ((aim.x - cx).trunc(), (aim.y - cy).trunc());
    if dx == 0.0 {
        return if dy == 0.0 { aim } else { Pt { x: cx, y: cy + b * dy.signum() } };
    }
    if in_line {
        if aim.y >= 0.0 && aim.y <= h {
            let ty = aim.y - cy;
            let tx = (a * a * (1.0 - (ty * ty) / (b * b))).sqrt();
            let tx = if tx.is_finite() { tx } else { 0.0 };
            return Pt { x: cx + if aim.x <= 0.0 { -tx } else { tx }, y: aim.y };
        }
        if aim.x >= 0.0 && aim.x <= w {
            let tx = aim.x - cx;
            let ty = (b * b * (1.0 - (tx * tx) / (a * a))).sqrt();
            let ty = if ty.is_finite() { ty } else { 0.0 };
            return Pt { x: aim.x, y: cy + if aim.y <= 0.0 { -ty } else { ty } };
        }
    }
    let t = a * b / (b * b * dx * dx + a * a * dy * dy).sqrt();
    Pt { x: cx + t * dx, y: cy + t * dy }
}
