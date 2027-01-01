//! The figures of flow charts and logic diagrams that are drawn with curves or a slant.
//!
//! Adapted from draw.io's `DataStoreShape`, `OffPageConnectorShape`, `DelayShape`, `OrShape`, `XorShape`, `LoopLimitShape`, `ManualInputShape`, `TapeShape`, `SwitchShape`, `DisplayShape`
//! and `DataStorageShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and Copyright (c) 2006-2015, draw.io AG): the same
//! points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Inset, Path, Seg};
use super::pen::{At, cubic, filled, line, move_to, quad, stroked};
use super::{held, share_of, stroke, through};
use crate::model::figures::lengths::Len;
use crate::style::Key;

/// The slant of a `manualInput` in px when the style says nothing.
const SLANT: f64 = 30.0;

/// How far the top and the foot of a `datastore` curve away: an eighth of the height in whole px, and the line's width less 1 px, no more than half the height.
fn lid(cx: &Ctx<'_>, h: &Len) -> Len {
    let more = Len::px(stroke(cx.style) - 1.0);
    (&(h * 0.125).rounded() + &more).max(&Len::ZERO).min(&(h * 0.5))
}

/// A store of data: a can seen from the side, with two more lids under its top.
pub(in crate::model::figures::outlines) fn datastore(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let d = &lid(cx, h);
    let zero = &Len::ZERO;
    let (over, under) = (&(d * (-1.0 / 3.0)), &(h + &(d * (1.0 / 3.0))));
    let foot = &(h - d);
    let body = vec![
        move_to((zero, d)),
        cubic((zero, over), (w, over), (w, d)),
        line((w, foot)),
        cubic((w, under), (zero, under), (zero, foot)),
        line((zero, d)),
    ];
    let mut lids = Vec::new();
    for (from, to) in [(1.0, 2.0), (1.5, 2.5), (2.0, 3.0)] {
        let (start, bow) = (&(d * from), &(d * to));
        lids.extend([move_to((zero, start)), cubic((zero, bow), (w, bow), (w, start))]);
    }
    vec![filled(body), stroked(lids)]
}

/// The label of a `datastore` is under its lids.
pub(in crate::model::figures::outlines) fn datastore_label(cx: &Ctx<'_>) -> Option<Inset> {
    let (_, h) = cx.sides();
    let top = (&lid(cx, &h) * 2.5).min(&h);
    Some(Inset { left: Len::ZERO, top, right: Len::ZERO, bottom: Len::ZERO })
}

/// A sheet with a point at its foot, a share `size` of the height.
pub(in crate::model::figures::outlines) fn off_page_connector(cx: &Ctx<'_>) -> Vec<Path> {
    let s = 1.0 - share_of(cx.style, Key::Size, 0.375);
    vec![Path::polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, s), (0.5, 1.0), (0.0, s)])]
}

/// A box with a round right end.
pub(in crate::model::figures::outlines) fn delay(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let d = &w.min(&(h * 0.5));
    let (near, middle) = (&(w - d), &(h * 0.5));
    vec![filled(vec![
        move_to((zero, zero)),
        line((near, zero)),
        quad((w, zero), (w, middle)),
        quad((w, h), (near, h)),
        line((zero, h)),
        line((zero, zero)),
    ])]
}

/// The nose of a logic gate, from the top left corner to the foot of the left side.
fn nose(w: &Len, h: &Len) -> Vec<Seg> {
    let zero = &Len::ZERO;
    let middle = &(h * 0.5);
    vec![move_to((zero, zero)), quad((w, zero), (w, middle)), quad((w, h), (zero, h))]
}

/// The `or` gate.
pub(in crate::model::figures::outlines) fn or(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let mut segs = nose(w, h);
    segs.push(line((&Len::ZERO, &Len::ZERO)));
    vec![filled(segs)]
}

/// The `xor` gate: the `or` gate with its back curved in.
pub(in crate::model::figures::outlines) fn xor(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let mut segs = nose(w, h);
    segs.push(quad((&(w * 0.5), &(h * 0.5)), (zero, zero)));
    vec![filled(segs)]
}

/// A box with its two top corners cut.
pub(in crate::model::figures::outlines) fn loop_limit(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let s = &held(cx.style, Key::Size, 20.0, &(w * 0.5)).min(h);
    let (far, low) = (&(w - s), &(s * 0.8));
    vec![filled(through(&[(s, zero), (far, zero), (w, low), (w, h), (zero, h), (zero, low), (s, zero)]))]
}

/// A box with a top that rises to the right.
pub(in crate::model::figures::outlines) fn manual_input(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let s = &held(cx.style, Key::Size, SLANT, h);
    vec![filled(through(&[(zero, h), (zero, s), (w, zero), (w, h), (zero, h)]))]
}

pub(in crate::model::figures::outlines) fn manual_input_label(cx: &Ctx<'_>) -> Option<Inset> {
    if !cx.style.flag(Key::BoundedLbl) {
        return None;
    }
    let (_, h) = cx.sides();
    Some(Inset { left: Len::ZERO, top: held(cx.style, Key::Size, SLANT, &h), right: Len::ZERO, bottom: Len::ZERO })
}

/// The share of the height that each wave of a `tape` takes.
fn swell(cx: &Ctx<'_>) -> f64 {
    share_of(cx.style, Key::Size, 0.4)
}

/// A strip of paper tape: a wave along its top and one along its foot.
pub(in crate::model::figures::outlines) fn tape(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let d = &(h * swell(cx));
    let half = &(d * 0.5);
    let (near, middle, far) = (&(w * 0.25), &(w * 0.5), &(w * 0.75));
    let (deep, over) = (&(d * 1.4), &(d * -0.4));
    let (foot, up, under) = (&(h - half), &(h - deep), &(h + &(d * 0.4)));
    let segs = vec![
        move_to((zero, half)),
        quad((near, deep), (middle, half)),
        quad((far, over), (w, half)),
        line((w, foot)),
        quad((far, up), (middle, foot)),
        quad((near, under), (zero, foot)),
        line((zero, half)),
    ];
    vec![filled(segs)]
}

pub(in crate::model::figures::outlines) fn tape_label(cx: &Ctx<'_>) -> Option<Inset> {
    if !cx.style.flag(Key::BoundedLbl) {
        return None;
    }
    let (_, h) = cx.sides();
    let d = &h * swell(cx);
    Some(Inset { left: Len::ZERO, top: d.clone(), right: Len::ZERO, bottom: d })
}

/// A star of four points with curved sides.
pub(in crate::model::figures::outlines) fn switch(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let hub: At<'_> = (&(w * 0.5), &(h * 0.5));
    let segs = vec![move_to((zero, zero)), quad(hub, (w, zero)), quad(hub, (w, h)), quad(hub, (zero, h)), quad(hub, (zero, zero))];
    vec![filled(segs)]
}

/// A screen: a point at its left and a round right end.
pub(in crate::model::figures::outlines) fn display(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let d = &w.min(&(h * 0.5));
    let s = &(w * share_of(cx.style, Key::Size, 0.25)).min(&(w - d));
    let (near, middle) = (&(w - d), &(h * 0.5));
    let segs = vec![
        move_to((zero, middle)),
        line((s, zero)),
        line((near, zero)),
        quad((w, zero), (w, middle)),
        quad((w, h), (near, h)),
        line((s, h)),
        line((zero, middle)),
    ];
    vec![filled(segs)]
}

/// A box whose left end bulges out and whose right end is curved in, by a share `size` of the width, or with `fixedSize=1` by `size` px.
pub(in crate::model::figures::outlines) fn data_storage(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let s = &if cx.style.flag(Key::FixedSize) { held(cx.style, Key::Size, 20.0, w) } else { w * share_of(cx.style, Key::Size, 0.1) };
    let middle = &(h * 0.5);
    let bend = &(s * -1.0);
    let segs = vec![move_to((s, zero)), line((w, zero)), quad((&(w - &(s * 2.0)), middle), (w, h)), line((s, h)), quad((bend, middle), (s, zero))];
    vec![filled(segs)]
}
