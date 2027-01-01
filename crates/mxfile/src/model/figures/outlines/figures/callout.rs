//! The outline of a `callout`: a box with a tail on its bottom, inside the shape's own box.

use super::super::{Path, Seg, Spot};
use super::round_box::{arc_middle, arc_to};
use super::{held, line_to, share_of, through};
use crate::model::figures::lengths::Len;
use crate::read::geom::clamp_px;
use crate::style::{Corners, Key, Radius, Style};

/// What a `callout`'s `size` and `base` are when the style says nothing, in px: how high its tail is, and how wide at its root.
pub(in crate::model::figures::outlines) const TAIL: (f64, f64) = (30.0, 20.0);

/// What a `callout`'s `position` and `position2` are when the style says nothing: the shares of the width where the root of its tail begins and where its tip is.
const PLACE: f64 = 0.5;

/// The outline of a `callout` in a frame of `w` by `h`: its body, and on the bottom of it the tail, `size` px high, whose root begins at `position` of the width and is `base` px wide,
/// and whose tip is at `position2` of the width on the bottom of the box. `rounded=1` rounds the four corners of the body, each held to half the sides that meet there, and never the
/// tip; draw.io softens the two bends at the root too, which are left sharp here.
///
/// The rows are the same at every size of the box: only the style says whether a corner is an arc.
///
/// Adapted from draw.io's `CalloutShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn callout(style: &Style, (w, h): &(Len, Len)) -> Path {
    let zero = &Len::ZERO;
    let body = &h.minus(&held(style, Key::Size, TAIL.0, h));
    let from = &w.times(share_of(style, Key::Position, PLACE));
    let to = &from.plus(&held(style, Key::Base, TAIL.1, w)).min(w);
    let tip = &w.times(share_of(style, Key::Position2, PLACE));
    let Some(Radius::Px(radius)) = style.corner(Corners::Polygon).filter(|corner| *corner != Radius::Px(0.0)) else {
        return Path::new(true, true, through(&[(zero, zero), (w, zero), (w, body), (to, body), (tip, h), (from, body), (zero, body), (zero, zero)]));
    };
    let r = &Len::px(clamp_px(radius)).min(&w.times(0.5)).min(&body.times(0.5));
    // The corners beside the tail have half of what is left of the bottom.
    let (right, left) = (&r.min(&w.minus(to).times(0.5)), &r.min(&from.times(0.5)));
    let [off, off_right, off_left] = &[r, right, left].map(arc_middle);
    Path::new(
        true,
        true,
        vec![
            Seg::MoveAt(Spot::new(zero, r)),
            arc_to((off, off), (r, zero)),
            line_to(&w.minus(r), zero),
            arc_to((&w.minus(off), off), (w, r)),
            line_to(w, &body.minus(right)),
            arc_to((&w.minus(off_right), &body.minus(off_right)), (&w.minus(right), body)),
            line_to(to, body),
            line_to(tip, h),
            line_to(from, body),
            line_to(left, body),
            arc_to((off_left, &body.minus(off_left)), (zero, &body.minus(left))),
            line_to(zero, r),
        ],
    )
}
