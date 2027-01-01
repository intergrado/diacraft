//! The outline of a `curlyBracket`: an open line with its point at the middle of its left side, never filled.

use super::super::{Path, Seg};
use super::share_of;
use crate::style::{Key, Style};

/// What a `curlyBracket`'s `size` is when the style says nothing: the stem's share of the width from the left.
const SIZE: f64 = 0.5;

/// The line of a `curlyBracket` opening east, from its top right corner: along the top to the stem at `size` of the width (a share, held to 0 to 1, which `fixedSize`
/// does not make px), down to the middle, out to the point on the left side and back over itself, down, and along the bottom. It never takes the fill, and the
/// `Rounding` of a polygon rounds its four bends (the fold at the point has no corner to round).
///
/// Adapted from draw.io's `CurlyBracketShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same points, as shares of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn curly(style: &Style) -> Path {
    let stem = share_of(style, Key::Size, SIZE);
    let points = [(1.0, 0.0), (stem, 0.0), (stem, 0.5), (0.0, 0.5), (stem, 0.5), (stem, 1.0), (1.0, 1.0)];
    let segs = points.iter().enumerate().map(|(i, p)| if i == 0 { Seg::Move(p.0, p.1) } else { Seg::Line(p.0, p.1) }).collect();
    Path::new(false, true, segs)
}
