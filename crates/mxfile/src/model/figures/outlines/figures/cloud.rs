//! The outline of a `cloud`: six cubic curves.

use super::super::{Path, Seg};

/// The curves of a `cloud`, each its control point from the pen, its control point into its end and its end, from the start [`START`] back to it.
///
/// Adapted from draw.io's `mxCloud.redrawPath` (`src/main/webapp/mxgraph/src/shape/mxCloud.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and
/// draw.io AG): the same points, written as shares of the box. See `NOTICE` and `docs/provenance.md`.
const CURVES: [[(f64, f64); 3]; 6] = [
    [(0.05, 0.25), (0.0, 0.5), (0.16, 0.55)],
    [(0.0, 0.66), (0.18, 0.9), (0.31, 0.8)],
    [(0.4, 1.0), (0.7, 1.0), (0.8, 0.8)],
    [(1.0, 0.8), (1.0, 0.6), (0.875, 0.5)],
    [(1.0, 0.3), (0.8, 0.1), (0.625, 0.2)],
    [(0.5, 0.05), (0.3, 0.05), (0.25, 0.25)],
];

/// Where a `cloud`'s outline begins and ends.
const START: (f64, f64) = (0.25, 0.25);

/// The outline of a `cloud`: one filled path of six cubic curves, which a resize stretches with the box as draw.io does.
pub(super) fn cloud() -> Path {
    let mut segs = Vec::with_capacity(CURVES.len() + 1);
    segs.push(Seg::Move(START.0, START.1));
    segs.extend(CURVES.iter().map(|&[c1, c2, to]| Seg::Cubic { c1, c2, to }));
    Path::new(true, true, segs)
}
