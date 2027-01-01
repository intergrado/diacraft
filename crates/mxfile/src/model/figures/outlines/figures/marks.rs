//! Figures made of bars and a fold: the note, the dimension line, the crossbar, the corner, the tee and the cross.
//!
//! Adapted from draw.io's `NoteShape2`, `DimensionShape`, `CrossbarShape`, `CornerShape`, `TeeShape` and `CrossShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and Copyright (c) 2006-2015, draw.io AG): the same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Inset, Path};
use super::pen::{At, filled, line, move_to, stroked};
use super::{held, share_of, stroke, through};
use crate::model::figures::lengths::Len;
use crate::style::Key;

/// The fold of a `note2` when the style says nothing, in px; its label keeps less room for it.
const FOLD: (f64, f64) = (30.0, 15.0);

/// A sheet with its top right corner folded down.
pub(in crate::model::figures::outlines) fn note2(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let s = &held(cx.style, Key::Size, FOLD.0, w).min(h);
    let near = &(w - s);
    let sheet: [At<'_>; 7] = [(zero, zero), (near, zero), (w, s), (w, h), (zero, h), (zero, zero), (zero, zero)];
    let fold = through(&[(near, zero), (near, s), (w, s)]);
    vec![filled(through(&sheet)), stroked(fold)]
}

/// With `boundedLbl=1` the label keeps the same room free at the foot as under the fold.
pub(in crate::model::figures::outlines) fn note2_label(cx: &Ctx<'_>) -> Option<Inset> {
    if !cx.style.flag(Key::BoundedLbl) {
        return None;
    }
    let (_, h) = cx.sides();
    let free = held(cx.style, Key::Size, FOLD.1, &h);
    Some(Inset { left: Len::ZERO, top: free.clone(), right: Len::ZERO, bottom: free })
}

/// Two upright lines with an arrow of two heads between them near the foot.
pub(in crate::model::figures::outlines) fn dimension(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let sw = stroke(cx.style);
    let a = &Len::px(10.0 + sw).min(w);
    let e = &Len::px(sw / 2.0).min(&(w * 0.5));
    let half = &(a * 0.5);
    let c = &(h - half).max(zero);
    let (up, down) = (&(c - half), &(c + half));
    let (near, far) = (&(e + a), &(&(w - a) - e));
    let end = &(w - e);
    let mut segs = vec![move_to((zero, zero)), line((zero, h))];
    for to in [(near, up), (near, down), (end, c)] {
        segs.extend([move_to((e, c)), line(to)]);
    }
    segs.extend([move_to((w, zero)), line((w, h))]);
    for to in [(far, up), (far, down)] {
        segs.extend([move_to((end, c)), line(to)]);
    }
    vec![stroked(segs)]
}

/// Two upright lines and a line between their middles.
pub(in crate::model::figures::outlines) fn crossbar(_: &Ctx<'_>) -> Vec<Path> {
    vec![Path::lines(&[((0.0, 0.0), (0.0, 1.0)), ((1.0, 0.0), (1.0, 1.0)), ((0.0, 0.5), (1.0, 0.5))])]
}

/// How wide the upright bar and how high the level bar of a `corner` or a `tee` are.
fn bars(cx: &Ctx<'_>, (w, h): &(Len, Len)) -> (Len, Len) {
    (held(cx.style, Key::Dx, 20.0, w), held(cx.style, Key::Dy, 20.0, h))
}

/// A bar along the top and a bar down the left side.
pub(in crate::model::figures::outlines) fn corner(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let (a, b) = &bars(cx, &(w.clone(), h.clone()));
    let zero = &Len::ZERO;
    vec![filled(through(&[(zero, zero), (w, zero), (w, b), (a, b), (a, h), (zero, h), (zero, zero)]))]
}

/// A bar along the top and a bar down the middle.
pub(in crate::model::figures::outlines) fn tee(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let (a, b) = &bars(cx, &(w.clone(), h.clone()));
    let zero = &Len::ZERO;
    let (left, right) = (&(&(w - a) * 0.5), &(&(w + a) * 0.5));
    vec![filled(through(&[(zero, zero), (w, zero), (w, b), (right, b), (right, h), (left, h), (left, b), (zero, b), (zero, zero)]))]
}

/// Two bars that cross in the middle, as thick as `size` of the shorter side.
pub(in crate::model::figures::outlines) fn cross(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let k = share_of(cx.style, Key::Size, 0.2);
    let s = &(w * k).min(&(h * k));
    let zero = &Len::ZERO;
    let (top, left) = (&(&(h - s) * 0.5), &(&(w - s) * 0.5));
    let (low, right) = (&(top + s), &(left + s));
    let points: [At<'_>; 13] = [
        (zero, top),
        (left, top),
        (left, zero),
        (right, zero),
        (right, top),
        (w, top),
        (w, low),
        (right, low),
        (right, h),
        (left, h),
        (left, low),
        (zero, low),
        (zero, top),
    ];
    vec![filled(through(&points))]
}
