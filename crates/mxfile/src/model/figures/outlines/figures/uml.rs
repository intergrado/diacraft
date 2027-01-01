//! The outlines of the UML shapes: the actor, the states, the component and the interfaces.
//!
//! Adapted from draw.io's source (Apache License 2.0): `mxActor.prototype.redrawPath` (`src/main/webapp/mxgraph/src/shape/mxActor.js`, Copyright (c) 2006-2015, JGraph Holdings Ltd and
//! Copyright (c) 2006-2015, draw.io AG) and `StateShape`, `ComponentShape`, `LollipopShape`, `RequiresShape`, `RequiredInterfaceShape`, `ProvidedRequiredInterfaceShape` and
//! `UmlDestroyShape` (`src/main/webapp/js/grapheditor/Shapes.js`): the same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Disc, Path, Seg};
use super::pen::{ellipse, filled, line, move_to, quad, stroked};
use super::{held, line_to, px_of, stroke, through};
use crate::model::figures::lengths::Len;
use crate::style::Key;

/// What a `component`'s `jettyWidth` and `jettyHeight` are when the style says nothing, in px.
const JETTY: (f64, f64) = (32.0, 12.0);

/// The figure of a person: a round head on round shoulders, as shares of the box.
pub(in crate::model::figures::outlines) fn actor(_: &Ctx<'_>) -> Vec<Path> {
    let (left, right) = (0.5 - 1.0 / 3.0, 0.5 + 1.0 / 3.0);
    let cubic = |c1, c2, to| Seg::Cubic { c1, c2, to };
    let segs = vec![
        Seg::Move(0.0, 1.0),
        cubic((0.0, 0.6), (0.0, 0.4), (0.5, 0.4)),
        cubic((left, 0.4), (left, 0.0), (0.5, 0.0)),
        cubic((right, 0.0), (right, 0.4), (0.5, 0.4)),
        cubic((1.0, 0.4), (1.0, 0.6), (1.0, 1.0)),
        Seg::Line(0.0, 1.0),
    ];
    vec![filled(segs)]
}

/// The disc of a start state: the ellipse of the box less 4 px, and no more than a fifth of a side, all round.
fn disc((w, h): &(Len, Len)) -> Path {
    let inset = &Len::px(4.0).min(&(w * 0.2)).min(&(h * 0.2));
    filled(vec![ellipse((inset, inset), (&(w - &(inset * 2.0)), &(h - &(inset * 2.0))))])
}

pub(in crate::model::figures::outlines) fn start_state(cx: &Ctx<'_>) -> Vec<Path> {
    vec![disc(&cx.sides())]
}

/// The disc of an end state, with the ring round it.
pub(in crate::model::figures::outlines) fn end_state(cx: &Ctx<'_>) -> Vec<Path> {
    vec![disc(&cx.sides()), stroked(vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })])]
}

/// A box with two jetties on its left side, whose px stay at any size: the body with the outer halves of the jetties, and the inner halves with no fill.
pub(in crate::model::figures::outlines) fn component(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let a = &held(cx.style, Key::JettyWidth, JETTY.0, w);
    let b = &held(cx.style, Key::JettyHeight, JETTY.1, h);
    let x0 = &(a * 0.5);
    let (p, q) = (&(&(h * 0.3) - &(b * 0.5)), &(&(h * 0.7) - &(b * 0.5)));
    let (p_end, q_end) = (&(p + b), &(q + b));
    let body = through(&[
        (x0, zero),
        (w, zero),
        (w, h),
        (x0, h),
        (x0, q_end),
        (zero, q_end),
        (zero, q),
        (x0, q),
        (x0, p_end),
        (zero, p_end),
        (zero, p),
        (x0, p),
        (x0, zero),
    ]);
    let mut inner = through(&[(x0, p), (a, p), (a, p_end), (x0, p_end)]);
    inner.extend(through(&[(x0, q), (a, q), (a, q_end), (x0, q_end)]));
    vec![filled(body), stroked(inner)]
}

/// A ball on a stick: the ball, `size` px wide at the middle of the top, and the stick to the foot of the box.
pub(in crate::model::figures::outlines) fn lollipop(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let s = &held(cx.style, Key::Size, 10.0, w).min(h);
    let x = &(&(w - s) * 0.5);
    let middle = &(w * 0.5);
    let ball = filled(vec![ellipse((x, &Len::ZERO), (s, s))]);
    vec![ball, stroked(through(&[(middle, s), (middle, h)]))]
}

/// A socket on a stick: the stick from below the half ring to the foot of the box, and the ring.
pub(in crate::model::figures::outlines) fn requires(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let s = &held(cx.style, Key::Size, 10.0, w).min(h);
    let i = &Len::px((px_of(cx.style, Key::Inset, 2.0) + stroke(cx.style)).max(0.0)).min(w).min(h);
    let middle = &(w * 0.5);
    let (near, far) = (&(&(&(w - s) * 0.5) - i), &(&(&(w + s) * 0.5) + i));
    let (low, half) = (&(s + i), &(s * 0.5));
    let stick = stroked(through(&[(middle, low), (middle, h)]));
    let ring = vec![move_to((near, half)), quad((near, low), (middle, low)), quad((far, low), (far, half))];
    vec![stick, stroked(ring)]
}

/// The half ring of the socket, the whole box.
pub(in crate::model::figures::outlines) fn required_interface(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let middle = &(h * 0.5);
    vec![stroked(vec![move_to((zero, zero)), quad((w, zero), (w, middle)), quad((w, h), (zero, h))])]
}

/// A ball in a socket: the ball, less `inset` px and the line all round, and the ring from the middle of the top round to the middle of the foot.
pub(in crate::model::figures::outlines) fn provided_required_interface(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let i = &Len::px((px_of(cx.style, Key::Inset, 2.0) + stroke(cx.style)).max(0.0)).min(&(w * 0.5)).min(&(h * 0.5));
    let zero = &Len::ZERO;
    let (middle, half) = (&(w * 0.5), &(h * 0.5));
    let ball = filled(vec![ellipse((zero, i), (&(w - &(i * 2.0)), &(h - &(i * 2.0))))]);
    let ring = vec![move_to((middle, zero)), quad((w, zero), (w, half)), quad((w, h), (middle, h))];
    vec![ball, stroked(ring)]
}

/// The cross that ends a lifeline.
pub(in crate::model::figures::outlines) fn destroy(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    vec![stroked(vec![move_to((w, zero)), line((zero, h)), move_to((zero, zero)), line_to(w, h)])]
}
