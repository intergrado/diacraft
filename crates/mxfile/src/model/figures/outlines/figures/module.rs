//! The outline of a `module`: a box with two jetties on its left side.

use super::super::Path;
use super::{px_of, through};
use crate::model::figures::lengths::Len;
use crate::style::{Key, Style};

/// What a `module`'s `jettyWidth` and `jettyHeight` are when the style says nothing, in px.
const JETTY: (f64, f64) = (20.0, 10.0);

/// The paths of a `module` in a frame of `w` by `h`: its body, half a jetty in from the left side, with the outer halves of its two jetties; and the inner halves, with no fill. The
/// jetties are `jettyWidth` by `jettyHeight` px at any size of the box. As in draw.io, their height is held in a box too low for them and their width is not held.
///
/// Adapted from draw.io's `ModuleShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn module(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let width = px_of(style, Key::JettyWidth, JETTY.0);
    let (x0, x1) = (Len::px(width / 2.0), Len::px(width));
    let dy = Len::px(px_of(style, Key::JettyHeight, JETTY.1));
    let low = h.minus(&dy);
    let top = dy.min(&low);
    let second = top.plus(&dy.times(2.0)).min(&low);
    let (top_end, second_end) = (top.plus(&dy), second.plus(&dy));
    let zero = &Len::ZERO;
    let body = through(&[
        (&x0, zero),
        (w, zero),
        (w, h),
        (&x0, h),
        (&x0, &second_end),
        (zero, &second_end),
        (zero, &second),
        (&x0, &second),
        (&x0, &top_end),
        (zero, &top_end),
        (zero, &top),
        (&x0, &top),
        (&x0, zero),
    ]);
    let mut inner = through(&[(&x0, &top), (&x1, &top), (&x1, &top_end), (&x0, &top_end)]);
    inner.extend(through(&[(&x0, &second), (&x1, &second), (&x1, &second_end), (&x0, &second_end)]));
    vec![Path::new(true, true, body), Path::new(false, true, inner)]
}
