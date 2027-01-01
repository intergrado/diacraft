//! The corners of the straight-sided outlines that a `perimeter` names, with the slant that `size` and `fixedSize` give.
//!
//! Adapted from draw.io's `ParallelogramPerimeter`, `TrapezoidPerimeter`, `StepPerimeter` and `HexagonPerimeter2` (`src/main/webapp/js/grapheditor/Shapes.js`, commit
//! `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use crate::read::geom::Pt;
use crate::style::{Direction, Key, Style};

/// The slant a style's `size` gives with no key, as a share and as px.
const SLANT: (f64, f64) = (0.2, 20.0);

/// The slant of a hexagon with no `size`: a share, or px.
const HEXAGON_SLANT: (f64, f64) = (0.25, 20.0);

/// The slant in px along a side of `side` px, held to 0 and 1 as a share and to 0 and `most` as px.
fn slant(style: &Style, default: (f64, f64), side: f64, most: f64) -> f64 {
    if style.flag(Key::FixedSize) {
        style.num(Key::Size).unwrap_or(default.1).min(most).max(0.0)
    } else {
        side * style.num(Key::Size).unwrap_or(default.0).clamp(0.0, 1.0)
    }
}

fn points(list: &[(f64, f64)]) -> Vec<Pt> {
    list.iter().map(|&(x, y)| Pt { x, y }).collect()
}

/// A parallelogram, whose top side begins the slant to the right.
pub(super) fn parallelogram(style: &Style, w: f64, h: f64) -> Vec<Pt> {
    if matches!(style.direction(), Direction::North | Direction::South) {
        let d = slant(style, SLANT, h, h);
        return points(&[(0.0, 0.0), (w, d), (w, h), (0.0, h - d)]);
    }
    let d = slant(style, SLANT, w, w * 0.5);
    points(&[(d, 0.0), (w, 0.0), (w - d, h), (0.0, h)])
}

/// A trapezoid, with its long side at the bottom until `direction` turns it.
pub(super) fn trapezoid(style: &Style, w: f64, h: f64) -> Vec<Pt> {
    match style.direction() {
        Direction::East => {
            let d = slant(style, SLANT, w, w * 0.5);
            points(&[(d, 0.0), (w - d, 0.0), (w, h), (0.0, h)])
        }
        Direction::West => {
            let d = slant(style, SLANT, w, w);
            points(&[(0.0, 0.0), (w, 0.0), (w - d, h), (d, h)])
        }
        Direction::North => {
            let d = slant(style, SLANT, h, h);
            points(&[(0.0, d), (w, 0.0), (w, h), (0.0, h - d)])
        }
        Direction::South => {
            let d = slant(style, SLANT, h, h);
            points(&[(0.0, 0.0), (w, d), (w, h - d), (0.0, h)])
        }
    }
}

/// A step: a tip at one end and a notch as deep at the other.
pub(super) fn step(style: &Style, w: f64, h: f64) -> Vec<Pt> {
    let (cx, cy) = (w * 0.5, h * 0.5);
    match style.direction() {
        Direction::East => {
            let d = slant(style, SLANT, w, w);
            points(&[(0.0, 0.0), (w - d, 0.0), (w, cy), (w - d, h), (0.0, h), (d, cy)])
        }
        Direction::West => {
            let d = slant(style, SLANT, w, w);
            points(&[(d, 0.0), (w, 0.0), (w - d, cy), (w, h), (d, h), (0.0, cy)])
        }
        Direction::North => {
            let d = slant(style, SLANT, h, h);
            points(&[(0.0, d), (cx, 0.0), (w, d), (w, h), (cx, h - d), (0.0, h)])
        }
        Direction::South => {
            let d = slant(style, SLANT, h, h);
            points(&[(0.0, 0.0), (cx, d), (w, 0.0), (w, h - d), (cx, h), (0.0, h - d)])
        }
    }
}

/// The hexagon of `hexagonPerimeter2`: tips at the middles of two sides, which `direction` turns.
pub(super) fn hexagon(style: &Style, w: f64, h: f64) -> Vec<Pt> {
    let (cx, cy) = (w * 0.5, h * 0.5);
    if matches!(style.direction(), Direction::North | Direction::South) {
        let d = slant(style, HEXAGON_SLANT, h, h);
        return points(&[(cx, 0.0), (w, d), (w, h - d), (cx, h), (0.0, h - d), (0.0, d)]);
    }
    let d = slant(style, HEXAGON_SLANT, w, w);
    points(&[(d, 0.0), (w - d, 0.0), (w, cy), (w - d, h), (d, h), (0.0, cy)])
}

/// The hexagon of the old name `hexagonPerimeter`: the corners are at a quarter and three quarters of the side they lie on.
pub(super) fn old_hexagon(style: &Style, w: f64, h: f64) -> Vec<Pt> {
    if matches!(style.direction(), Direction::North | Direction::South) {
        let (cx, a, b) = (w * 0.5, h * 0.25, h * 0.75);
        return points(&[(cx, 0.0), (w, a), (w, b), (cx, h), (0.0, b), (0.0, a)]);
    }
    let (cy, a, b) = (h * 0.5, w * 0.25, w * 0.75);
    points(&[(a, 0.0), (b, 0.0), (w, cy), (b, h), (a, h), (0.0, cy)])
}
