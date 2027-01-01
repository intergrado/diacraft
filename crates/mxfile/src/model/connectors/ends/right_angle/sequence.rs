//! The bends of `sequenceEdgeStyle`, a message (S-R65 point 4): level between two shapes, and two bends beside a shape that writes to itself.
//!
//! Adapted from draw.io's `mxEdgeStyle.SequenceMessage`, `getSequenceAnchorY` and `getSequenceMessageX` (`src/main/webapp/js/grapheditor/Shapes.js`) and
//! `Graph.getSequenceSelfCallPoints` (`src/main/webapp/js/grapheditor/Graph.js`), commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0, Copyright (c)
//! 2006-2015, JGraph Holdings Ltd and draw.io AG: see `NOTICE` and `docs/provenance.md`.

use super::Terminal;
use crate::read::geom::{Pt, Rect};

/// How far a self-message reaches to the right of its shape, and how far down it returns, in px.
const SELF: f64 = 30.0;

/// How far outside a box the bend of a message goes when the middle between the two shapes is inside it, in px.
const CLEAR: f64 = 1.0;

/// Where the outline of an end's shape is met from far off: its top and its foot on the line down the middle, and the x of its right side level with `level`.
pub(super) struct Reach {
    pub(super) top: f64,
    pub(super) foot: f64,
    pub(super) beside: f64,
}

/// The bends of a message from `source` to `target` with the waypoints `way`; `same` when both ends name one shape. `reach` measures an end's outline for a level.
pub(super) fn bends([source, target]: &[Terminal; 2], way: &[Pt], same: bool, reach: impl Fn(usize, f64) -> Option<Reach>) -> Vec<Pt> {
    let fixed = [source, target].map(|end| (!end.floating).then_some(end.at));
    let boxes = [source, target].map(|end| end.shape.map(|shape| shape.rect));
    if let ([Some(shape), _], true) = (boxes, same && way.len() <= 2) {
        return to_itself(shape, fixed, way, &reach);
    }
    let [Some(a), Some(b)] = boxes else { return way.to_vec() };
    if way.len() > 1 || same {
        return way.to_vec();
    }
    level(fixed, way.first().copied(), [a, b], &reach).map(|y| Pt { x: between(a, b), y }).into_iter().collect()
}

/// The height of a message between two shapes; `None` when it has no bend and may slant.
fn level(fixed: [Option<Pt>; 2], way: Option<Pt>, [a, b]: [Rect; 2], reach: &impl Fn(usize, f64) -> Option<Reach>) -> Option<f64> {
    let held = |end: usize, y: f64| reach(end, y).filter(|r| y >= r.top && y <= r.foot).map(|_| y);
    match fixed {
        [Some(_), Some(_)] => None,
        [Some(point), None] => held(1, point.y),
        [None, Some(point)] => held(0, point.y),
        [None, None] => {
            let y = way.map_or_else(|| (a.centre().y + b.centre().y) / 2.0, |p| p.y);
            let (one, two) = (reach(0, y)?, reach(1, y)?);
            let (top, foot) = (one.top.max(two.top), one.foot.min(two.foot));
            (top <= foot).then(|| y.max(top).min(foot))
        }
    }
}

/// Where the bend of a level message stands: halfway between the two middles, and clear of both boxes.
fn between(a: Rect, b: Rect) -> f64 {
    let (from, to) = (a.centre().x, b.centre().x);
    let toward = from <= to;
    let mut x = (from + to) / 2.0;
    for (r, right) in [(a, toward), (b, !toward)] {
        if x > r.x && x < r.right() {
            x = if right { r.right() + CLEAR } else { r.x - CLEAR };
        }
    }
    x
}

/// The two bends of a message from a shape to itself.
fn to_itself(shape: Rect, fixed: [Option<Pt>; 2], way: &[Pt], reach: &impl Fn(usize, f64) -> Option<Reach>) -> Vec<Pt> {
    let [from, to] = fixed;
    let first = way.first().copied();
    let second = way.get(1).copied();
    let y1 = from.or(first).map_or_else(|| shape.centre().y, |p| p.y);
    let y2 = to.or(second).map_or(y1 + SELF, |p| p.y);
    let x = first.map_or_else(|| reach(0, y1).map_or_else(|| shape.right(), |r| r.beside) + SELF, |p| p.x);
    vec![Pt { x, y: y1 }, Pt { x, y: y2 }]
}
