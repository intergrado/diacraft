//! The outline of a `cube`: a box seen from its front, its depth to the top left.

use super::super::Path;
use super::{held, through};
use crate::model::figures::lengths::Len;
use crate::style::{Key, Style};

/// What a `cube`'s `size` is when the style says nothing: its depth in px.
pub(in crate::model::figures::outlines) const SIZE: f64 = 20.0;

/// The paths of a `cube` in a frame of `w` by `h`: its outline, whose depth of `size` px goes to the top left, and the three edges that meet at the front's corner, with no fill. The
/// depth is held to the shorter side. draw.io shades the top and the left side by `darkOpacity` and `darkOpacity2`: a shape here has one fill, so they are kept for the save alone.
///
/// Adapted from draw.io's `CubeShape.prototype.paintVertexShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the
/// same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn cube(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let s = &held(style, Key::Size, SIZE, w).min(h);
    let outline = through(&[(zero, zero), (&w.minus(s), zero), (w, s), (w, h), (s, h), (zero, &h.minus(s)), (zero, zero)]);
    let mut edges = through(&[(s, h), (s, s), (zero, zero)]);
    edges.extend(through(&[(s, s), (w, s)]));
    vec![Path::new(true, true, outline), Path::new(false, true, edges)]
}
