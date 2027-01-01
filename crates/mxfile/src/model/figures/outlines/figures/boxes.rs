//! Boxes with a figure in them, and the box that draws nothing.
//!
//! Adapted from draw.io's `MessageShape`, `ExtendedShape`, `PlusShape`, `ProcessShape`, `InternalStorageShape`, `AssociativeEntity`, `CollateShape`, `SortShape` and `TransparentShape`
//! (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and Copyright (c) 2006-2015, draw.io AG): the same points, as lengths in
//! the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Inset, Path, Seg};
use super::pen::{line, move_to, rect, stroked, whole_box};
use super::{held, px_of, share_of, stroke};
use crate::model::figures::lengths::Len;
use crate::style::{Key, Style};

/// The points at the middle of each side of the box, as shares.
const DIAMOND: [(f64, f64); 4] = [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)];

/// The `size` of the bars of a `process2` with no key: a share of the width, or with `fixedSize=1` px.
const BAR: f64 = 0.1;

/// An envelope.
pub(in crate::model::figures::outlines) fn message(_: &Ctx<'_>) -> Vec<Path> {
    let flap = vec![Seg::Move(0.0, 0.0), Seg::Line(0.5, 0.5), Seg::Line(1.0, 0.0)];
    vec![whole_box(), Path::new(false, true, flap)]
}

/// How far in from each side the second box of an `ext` with `double=1` is: 2 px, or the line's width and 1 px, and `margin` px more; no more than half a side.
fn inner(style: &Style, (w, h): &(Len, Len)) -> Option<Len> {
    if !style.flag(Key::Double) {
        return None;
    }
    let px = (stroke(style) + 1.0).max(2.0) + px_of(style, Key::Margin, 0.0);
    Some(Len::px(px.max(0.0)).min(&(w * 0.5)).min(&(h * 0.5)))
}

/// A box, or with `double=1` a box in a box.
pub(in crate::model::figures::outlines) fn ext(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let mut paths = vec![whole_box()];
    if let Some(m) = &inner(cx.style, &(w.clone(), h.clone())) {
        let room = |side: &Len| side - &(m * 2.0);
        paths.push(stroked(rect((m, m), (&room(w), &room(h)))));
    }
    paths
}

pub(in crate::model::figures::outlines) fn ext_label(cx: &Ctx<'_>) -> Option<Inset> {
    let m = inner(cx.style, &cx.sides())?;
    Some(Inset { left: m.clone(), top: m.clone(), right: m.clone(), bottom: m })
}

/// A box with a cross in it, as far in from each side as a fifth of the shorter side and 1 px.
pub(in crate::model::figures::outlines) fn plus(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let b = &(&(w * 0.2).min(&(h * 0.2)) + &Len::px(1.0));
    let (middle, half) = (&(w * 0.5), &(h * 0.5));
    let cross = vec![move_to((middle, b)), line((middle, &(h - b))), move_to((b, half)), line((&(w - b), half))];
    vec![whole_box(), stroked(cross)]
}

/// How far each bar of a `process2` or a `process` is from its side, when `size` is px (`fixedSize=1`): at most the whole width, so that past half of it the two bars change places.
fn bar_px(style: &Style, width: &Len) -> Len {
    held(style, Key::Size, BAR, width)
}

/// A box with a bar at its left and its right. A `process` is the same shape.
pub(in crate::model::figures::outlines) fn process2(cx: &Ctx<'_>) -> Vec<Path> {
    if cx.style.flag(Key::FixedSize) {
        let (w, h) = &cx.sides();
        let zero = &Len::ZERO;
        let s = &bar_px(cx.style, w);
        let far = &(w - s);
        return vec![whole_box(), stroked(vec![move_to((s, zero)), line((s, h)), move_to((far, zero)), line((far, h))])];
    }
    let s = share_of(cx.style, Key::Size, BAR);
    vec![whole_box(), Path::lines(&[((s, 0.0), (s, 1.0)), ((1.0 - s, 0.0), (1.0 - s, 1.0))])]
}

/// The label of a `process2` or a `process` stands between its bars.
pub(in crate::model::figures::outlines) fn process2_label(cx: &Ctx<'_>) -> Option<Inset> {
    let (w, _) = cx.sides();
    let s = if cx.style.flag(Key::FixedSize) { bar_px(cx.style, &w) } else { &w * share_of(cx.style, Key::Size, BAR) };
    Some(Inset { left: s.clone(), top: Len::ZERO, right: s, bottom: Len::ZERO })
}

/// A box with a line under its top and right of its left side, `dx` and `dy` px in.
pub(in crate::model::figures::outlines) fn internal_storage(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let a = &held(cx.style, Key::Dx, 20.0, w);
    let b = &held(cx.style, Key::Dy, 20.0, h);
    vec![whole_box(), stroked(vec![move_to((zero, b)), line((w, b))]), stroked(vec![move_to((a, zero)), line((a, h))])]
}

/// A box with a rhombus in it.
pub(in crate::model::figures::outlines) fn associative_entity(_: &Ctx<'_>) -> Vec<Path> {
    vec![whole_box(), Path::new(false, true, Path::polygon(&DIAMOND).segs)]
}

/// Two triangles that meet in the middle.
pub(in crate::model::figures::outlines) fn collate(_: &Ctx<'_>) -> Vec<Path> {
    vec![Path::polygon(&[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5)]), Path::polygon(&[(0.0, 1.0), (1.0, 1.0), (0.5, 0.5)])]
}

/// A rhombus with a line across its middle.
pub(in crate::model::figures::outlines) fn sort_shape(_: &Ctx<'_>) -> Vec<Path> {
    vec![Path::polygon(&DIAMOND), Path::lines(&[((0.0, 0.5), (1.0, 0.5))])]
}

/// Nothing is drawn: the text stands alone.
pub(in crate::model::figures::outlines) fn transparent(_: &Ctx<'_>) -> Vec<Path> {
    Vec::new()
}
