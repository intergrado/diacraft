//! Figures drawn in isometric view, which is 30 degrees up from level.
//!
//! Adapted from draw.io's `IsoRectangleShape`, `IsoCubeShape` and `IsoCubeShape2` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph
//! Holdings Ltd and Copyright (c) 2006-2015, draw.io AG): the same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Path};
use super::pen::{At, filled, line, move_to, stroked};
use super::through;
use crate::model::figures::lengths::Len;
use crate::style::Key;

/// The height of a side of an isometric figure that runs over a width of 1.
fn slope() -> f64 {
    30f64.to_radians().tan()
}

/// The widest figure of the box whose height is `tall` of its width.
fn widest((w, h): &(Len, Len), tall: f64) -> Len {
    w.min(&(h * (1.0 / tall)))
}

/// The top of a box in isometric view, a rhombus.
pub(in crate::model::figures::outlines) fn rectangle(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let m = &widest(&(w.clone(), h.clone()), slope());
    let t = (0.5 - slope()) / 2.0;
    let x = &(&(w - m) * 0.5);
    let y = &(&(&(h - m) * 0.5) + &(m * 0.25));
    let (middle, right) = (&(x + &(m * 0.5)), &(x + m));
    let side = &(y + &(m * 0.25));
    let (top, foot) = (&(y + &(m * t)), &(y + &(m * (0.5 - t))));
    vec![filled(through(&[(x, side), (middle, top), (right, side), (middle, foot), (x, side)]))]
}

/// A cube: its outline, and the three edges that meet in front.
pub(in crate::model::figures::outlines) fn cube(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let m = &widest(&(w.clone(), h.clone()), 0.5 + slope());
    let t = (0.5 - slope()) / 2.0;
    let x = &(&(w - m) * 0.5);
    let y = &(&(h - m) * 0.5);
    let (middle, right) = (&(x + &(m * 0.5)), &(x + m));
    let (upper, lower) = (&(y + &(m * 0.25)), &(y + &(m * 0.75)));
    let (top, hub, foot) = (&(y + &(m * t)), &(y + &(m * (0.5 - t))), &(y + &(m * (1.0 - t))));
    let outline: [At<'_>; 7] = [(x, upper), (middle, top), (right, upper), (right, lower), (middle, foot), (x, lower), (x, upper)];
    let edges = vec![move_to((x, upper)), line((middle, hub)), line((right, upper)), move_to((middle, hub)), line((middle, foot))];
    vec![filled(through(&outline)), stroked(edges)]
}

/// A box of the whole frame whose faces run at `isoAngle` degrees, 0.9 of it on the page.
pub(in crate::model::figures::outlines) fn cube2(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let angle = cx.style.num(Key::IsoAngle).unwrap_or(15.0).clamp(0.01, 94.0);
    let a = &(w * (0.9 * angle).to_radians().tan()).min(&(h * 0.5));
    let zero = &Len::ZERO;
    let middle = &(w * 0.5);
    let (low, hub) = (&(h - a), &(a * 2.0));
    let outline: [At<'_>; 7] = [(middle, zero), (w, a), (w, low), (middle, h), (zero, low), (zero, a), (middle, zero)];
    let edges = vec![move_to((zero, a)), line((middle, hub)), line((w, a)), move_to((middle, hub)), line((middle, h))];
    vec![filled(through(&outline)), stroked(edges)]
}
