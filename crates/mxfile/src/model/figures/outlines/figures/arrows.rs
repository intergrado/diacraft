//! The outlines of a `singleArrow`, a shaft and one head, and of a `doubleArrow`, a shaft and a head at each end.

use super::share_of;
use crate::style::{Key, Style};

/// What the arrows' `arrowWidth` is when the style says nothing: the shaft's share of the height.
const WIDTH: f64 = 0.3;

/// What the arrows' `arrowSize` is when the style says nothing: a head's share of the width.
const SIZE: f64 = 0.2;

/// The corners of a `singleArrow` pointing east, from the shaft's top-left corner.
///
/// Adapted from draw.io's `SingleArrowShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same corners, as shares of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn single(style: &Style) -> [(f64, f64); 7] {
    let (top, bottom, head) = measures(style);
    let neck = 1.0 - head;
    [(0.0, top), (neck, top), (neck, 0.0), (1.0, 0.5), (neck, 1.0), (neck, bottom), (0.0, bottom)]
}

/// The corners of a `doubleArrow` lying east and west, from its west point.
///
/// Adapted from draw.io's `DoubleArrowShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same corners, as shares of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn double(style: &Style) -> [(f64, f64); 10] {
    let (top, bottom, head) = measures(style);
    let neck = 1.0 - head;
    [(0.0, 0.5), (head, 0.0), (head, top), (neck, top), (neck, 0.0), (1.0, 0.5), (neck, 1.0), (neck, bottom), (head, bottom), (head, 1.0)]
}

/// The top and the bottom of an arrow's shaft, centred, and the length of a head, as shares of the box: `arrowWidth` of the height and `arrowSize` of the width.
fn measures(style: &Style) -> (f64, f64, f64) {
    let width = share_of(style, Key::ArrowWidth, WIDTH);
    let top = (1.0 - width) / 2.0;
    (top, top + width, share_of(style, Key::ArrowSize, SIZE))
}
