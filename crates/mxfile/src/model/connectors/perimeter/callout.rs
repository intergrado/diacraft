//! A callout with its tail, for the ends of `calloutPerimeter` that are in line with the tail or with its root.
//!
//! Adapted from draw.io's `getCalloutOutline` (`src/main/webapp/js/grapheditor/Shapes.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0, Copyright (c)
//! 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use super::polygon_point::outline_point;
use super::rectangle::rectangle;
use crate::model::drawing::groups::turn;
use crate::read::geom::{Pt, Rect};
use crate::style::{Direction, Key, Style};

/// What `size` and `base` are when the style says nothing, in px: how high the tail is, and how wide at its root.
const TAIL: (f64, f64) = (30.0, 20.0);

/// What `position` and `position2` are when the style says nothing: the shares of the width where the root of the tail begins and where its tip is.
const PLACE: f64 = 0.5;

/// The callout as it is painted, its corners sharp, in a box of `w` by `h` px, turned by `direction`.
pub(super) fn tail_outline(style: &Style, w: f64, h: f64) -> Vec<Pt> {
    let direction = style.direction();
    let upright = matches!(direction, Direction::North | Direction::South);
    let (wide, high) = if upright { (h, w) } else { (w, h) };
    let size = style.num(Key::Size).unwrap_or(TAIL.0).min(high).max(0.0);
    let root = wide * style.num(Key::Position).unwrap_or(PLACE).clamp(0.0, 1.0);
    let tip = wide * style.num(Key::Position2).unwrap_or(PLACE).clamp(0.0, 1.0);
    let base = style.num(Key::Base).unwrap_or(TAIL.1).min(wide).max(0.0);
    let body = high - size;
    let painted = [(0.0, 0.0), (wide, 0.0), (wide, body), (wide.min(root + base), body), (tip, high), (root.max(0.0), body), (0.0, body)];
    let degrees = match direction {
        Direction::North => 270.0,
        Direction::West => 180.0,
        Direction::South => 90.0,
        Direction::East => 0.0,
    };
    painted
        .iter()
        .map(|&(x, y)| {
            let at = turn(Pt { x: x - wide * 0.5, y: y - high * 0.5 }, degrees);
            Pt { x: at.x + w * 0.5, y: at.y + h * 0.5 }
        })
        .collect()
}

/// The end on a callout of a box of `size` whose body is `body` (x, y, width, height): on the body, but on the line of the tail for an end in line that the tail or its root
/// takes.
pub(super) fn callout_end((w, h): (f64, f64), (x, y, wide, high): (f64, f64, f64, f64), tail: &[Pt], aim: Pt, in_line: bool) -> Pt {
    let inner = rectangle(wide, high, Pt { x: aim.x - x, y: aim.y - y }, in_line);
    let body = Pt { x: inner.x + x, y: inner.y + y };
    if !in_line || tail.is_empty() {
        return body;
    }
    let centre = Pt { x: w * 0.5, y: h * 0.5 };
    let on_tail = outline_point(tail, centre, Rect { x: 0.0, y: 0.0, width: w, height: h }, aim, true);
    match on_tail {
        Some(p) if (p.x - aim.x).abs().min((p.y - aim.y).abs()) < 0.01 && (p.x - body.x).abs().max((p.y - body.y).abs()) > 0.5 => p,
        _ => body,
    }
}
