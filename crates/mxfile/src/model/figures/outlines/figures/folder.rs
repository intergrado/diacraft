//! The outline of a `folder`: a box with a tab on its top.

use super::super::Path;
use super::round_box::round_box;
use super::{held, px_of, through};
use crate::model::figures::lengths::Len;
use crate::style::{Key, Style};

/// What a `folder`'s `tabWidth` and `tabHeight` are when the style says nothing, in px.
const TAB: (f64, f64) = (60.0, 20.0);

/// What a `folder`'s `arcSize` is when the style says nothing: a share of the shorter side (not a percentage, as a rectangle's is), or px with `absoluteArcSize`.
const ARC: f64 = 0.1;

/// The paths of a `folder` in a frame of `w` by `h`: the tab and the body in one section, and the triangle of `folderSymbol=triangle`, with no fill. The tab is `tabWidth` by
/// `tabHeight` px at any size of the box, held in it as draw.io holds it: with room for a corner of the body at each end, rounded or not. `rounded=1` rounds the body's corners alone.
///
/// The rows are the same at every size of the box: only the style says whether a corner is an arc.
///
/// Adapted from draw.io's `FolderShape.prototype.paintVertexShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the
/// same points, as lengths in the box. draw.io leaves the tab open along the body's top, whose line is drawn there; here it is closed, so that each of the two is a ring of the fill. See
/// `NOTICE` and `docs/provenance.md`.
pub(super) fn folder(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let base = held(style, Key::TabHeight, TAB.1, h);
    let corner = corner(style, (w, h), &base);
    let tab = held(style, Key::TabWidth, TAB.0, w).max(&corner).min(&w.minus(&corner));
    let round = style.flag(Key::Rounded) && arc_size(style) > 0.0;
    let r = if round { corner } else { Len::ZERO };
    let (from, to) = if style.text(Key::TabPosition) == Some("left") { (r.clone(), tab) } else { (w.minus(&tab), w.minus(&r)) };
    let mut segs = through(&[(&from, &base), (&from, zero), (&to, zero), (&to, &base), (&from, &base)]);
    if round {
        segs.extend(round_box(w, (&base, h), &r));
    } else {
        segs.extend(through(&[(zero, &base), (w, &base), (w, h), (zero, h), (zero, &base)]));
    }
    let mut paths = vec![Path::new(true, true, segs)];
    if style.text(Key::FolderSymbol) == Some("triangle") {
        let [left, middle, right] = [30.0, 20.0, 10.0].map(|px| w.minus(&Len::px(px)));
        let (foot, tip) = (base.plus(&Len::px(20.0)), base.plus(&Len::px(10.0)));
        paths.push(Path::new(false, true, through(&[(&left, &foot), (&middle, &tip), (&right, &foot), (&left, &foot)])));
    }
    paths
}

/// The radius of the corners of a `folder`'s body in a frame of `w` by `h` with a tab `base` high, held to half the width and half the body.
pub(in crate::model::figures::outlines) fn corner(style: &Style, (w, h): (&Len, &Len), base: &Len) -> Len {
    let size = arc_size(style);
    let corner = if style.flag(Key::AbsoluteArcSize) { Len::px(size) } else { w.times(size).min(&h.times(size)) };
    corner.min(&w.times(0.5)).min(&h.minus(base).times(0.5))
}

/// A `folder`'s `arcSize`, at least nothing.
fn arc_size(style: &Style) -> f64 {
    px_of(style, Key::ArcSize, ARC).max(0.0)
}
