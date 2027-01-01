//! The bends of `isometricEdgeStyle` (S-R65 point 3): along the two axes that stand 30 degrees off the level.
//!
//! Adapted from draw.io's `mxEdgeStyle.IsometricConnector` (`src/main/webapp/js/grapheditor/Shapes.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use std::f64::consts::FRAC_PI_6;

use super::Terminal;
use crate::read::geom::Pt;

/// The three bends from `source` to `target` through the turning place `waypoint`, else halfway between them. The first axis runs up to the right, or with `upright_first` up to
/// the left.
pub(super) fn bends(source: &Terminal, target: &Terminal, waypoint: Option<Pt>, upright_first: bool) -> Vec<Pt> {
    let (from, to) = (middle(source), middle(target));
    let turn = waypoint.unwrap_or(Pt { x: from.x + (to.x - from.x) / 2.0, y: from.y + (to.y - from.y) / 2.0 });
    let (cos, sin) = (FRAC_PI_6.cos(), FRAC_PI_6.sin());
    // The axis up to the right and the axis up to the left, and how far along each the way from one place to another goes.
    let (right, left) = ((cos, -sin), (-cos, -sin));
    let split = |a: Pt, b: Pt| {
        let (x, y) = (b.x - a.x, b.y - a.y);
        let along_right = (left.1 * x - left.0 * y) / (right.0 * left.1 - right.1 * left.0);
        let along_left = (right.1 * x - right.0 * y) / (right.1 * left.0 - right.0 * left.1);
        if upright_first { [(left, along_left), (right, along_right)] } else { [(right, along_right), (left, along_left)] }
    };
    let step = |at: Pt, (axis, length): ((f64, f64), f64)| Pt { x: at.x + axis.0 * length, y: at.y + axis.1 * length };
    let [first, second] = split(from, turn);
    let one = step(from, first);
    let two = step(one, second);
    let [_, last] = split(two, to);
    vec![one, two, step(two, last)]
}

/// Where the router counts an end from: its own point, else the middle of its shape.
fn middle(end: &Terminal) -> Pt {
    match end.shape {
        Some(shape) if end.floating => shape.rect.centre(),
        _ => end.at,
    }
}
