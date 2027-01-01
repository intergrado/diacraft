//! The state of a UML state machine.
//!
//! Adapted from draw.io's `StateShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and Copyright (c) 2006-2015, draw.io
//! AG): the same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Inset, Path};
use super::pen::{ellipse, filled, line, move_to, stroked};
use super::round_box::{arc_to, round_rect};
use super::through;
use crate::model::figures::lengths::Len;
use crate::read::geom::clamp_px;
use crate::style::Key;

/// Where a connection point stands left of the box, and how far in the box begins then.
const CONNECTION: f64 = 10.0;

/// The radius of the corners of a box of `w` by `h` with `rounded=1`: `arcSize` of the shorter side (a tenth when the style says nothing), or `arcSize` px with `absoluteArcSize=1`.
fn radius(cx: &Ctx<'_>, w: &Len, h: &Len) -> Len {
    let size = cx.style.num(Key::ArcSize).unwrap_or(0.1);
    let asked = if cx.style.flag(Key::AbsoluteArcSize) {
        Len::px(clamp_px(size).max(0.0))
    } else {
        let share = size.clamp(0.0, 0.5);
        (w * share).min(&(h * share))
    };
    asked.min(&(w * 0.5)).min(&(h * 0.5))
}

/// The boxes of the sign of a state that holds others: two small boxes with round corners at the foot, joined by a line.
fn collapsed(w: &Len, h: &Len) -> Vec<Path> {
    let (side, corner) = (&Len::px(10.0), &Len::px(3.0));
    let (top, foot) = (&(h - &Len::px(20.0)), &(h - &Len::px(10.0)));
    let (first, second) = (&(w - &Len::px(40.0)), &(w - &Len::px(20.0)));
    let level = &(h - &Len::px(15.0));
    let sign = |left: &Len| filled(round_rect((left, &(left + side)), (top, foot), corner));
    let mut boxes = vec![sign(first), sign(second)];
    for path in &mut boxes {
        path.fill = false;
    }
    boxes.push(stroked(through(&[(&(w - &Len::px(30.0)), level), (second, level)])));
    boxes
}

/// The half of the connection point's circle left of the box: filled, with no line.
fn left_half(middle: &Len) -> Path {
    let edge = Len::px(CONNECTION);
    let top = middle - &edge;
    let bottom = middle + &edge;
    let segs = vec![move_to((&edge, &top)), arc_to((&Len::ZERO, middle), (&edge, &bottom)), line((&edge, &top))];
    Path::new(true, false, segs)
}

pub(in crate::model::figures::outlines) fn state(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let zero = &Len::ZERO;
    let way = cx.style.own_value("umlStateConnection").filter(|way| matches!(*way, "connPointRefEntry" | "connPointRefExit"));
    let left = &if way.is_some() { Len::px(CONNECTION).min(w) } else { Len::ZERO };
    let body = if cx.style.flag(Key::Rounded) {
        round_rect((left, w), (zero, h), &radius(cx, &(w - left), h))
    } else {
        through(&[(left, zero), (w, zero), (w, h), (left, h), (left, zero)])
    };
    let mut paths = vec![filled(body)];
    if let Some(way) = way {
        let middle = &(h * 0.5);
        let dot = &Len::px(20.0);
        let circle = ellipse((zero, &(middle - &Len::px(CONNECTION))), (dot, dot));
        if cx.frame().0 >= CONNECTION {
            paths.push(left_half(middle));
            paths.push(stroked(vec![circle]));
        } else {
            paths.push(filled(vec![circle]));
        }
        if way == "connPointRefExit" {
            let (near, far) = (&Len::px(5.0), &Len::px(15.0));
            let (up, down) = (&(middle - &Len::px(5.0)), &(middle + &Len::px(5.0)));
            paths.push(stroked(vec![move_to((near, up)), line((far, down)), move_to((far, up)), line((near, down))]));
        }
    }
    if cx.style.own_value("umlStateSymbol") == Some("collapseState") {
        paths.extend(collapsed(w, h));
    }
    paths
}

/// With `boundedLbl=1` the label of a state with a connection point is right of the point.
pub(in crate::model::figures::outlines) fn label(cx: &Ctx<'_>) -> Option<Inset> {
    let connected = matches!(cx.style.own_value("umlStateConnection"), Some("connPointRefEntry" | "connPointRefExit"));
    if !(cx.style.flag(Key::BoundedLbl) && connected) {
        return None;
    }
    let (w, _) = cx.sides();
    Some(Inset { left: Len::px(CONNECTION).min(&w), top: Len::ZERO, right: Len::ZERO, bottom: Len::ZERO })
}
