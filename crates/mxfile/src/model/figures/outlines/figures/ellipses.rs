//! Ellipses with lines across them.
//!
//! Adapted from draw.io's `OrEllipseShape`, `SumEllipseShape`, `SortShape`'s `LineEllipseShape` and `TapeDataShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and Copyright (c) 2006-2015, draw.io AG): the same points, as shares of the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Disc, Line, Path, Seg};
use super::pen::filled;
use crate::style::Key;

/// Where the diagonals of the sum sign end, a share of each side in from it.
const SUM: f64 = 0.145;

/// The ellipse of the box, with `lines` over it, each with no fill.
fn crossed(lines: &[&[Line]]) -> Vec<Path> {
    let mut paths = vec![filled(vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })])];
    paths.extend(lines.iter().map(|group| Path::lines(group)));
    paths
}

pub(in crate::model::figures::outlines) fn or_ellipse(_: &Ctx<'_>) -> Vec<Path> {
    crossed(&[&[((0.0, 0.5), (1.0, 0.5))], &[((0.5, 0.0), (0.5, 1.0))]])
}

pub(in crate::model::figures::outlines) fn sum_ellipse(_: &Ctx<'_>) -> Vec<Path> {
    let far = 1.0 - SUM;
    crossed(&[&[((SUM, SUM), (far, far))], &[((far, SUM), (SUM, far))]])
}

/// An ellipse with a level line, or with `line=vertical` an upright one.
pub(in crate::model::figures::outlines) fn line_ellipse(cx: &Ctx<'_>) -> Vec<Path> {
    let line = if cx.style.text(Key::Line) == Some("vertical") { ((0.5, 0.0), (0.5, 1.0)) } else { ((0.0, 0.5), (1.0, 0.5)) };
    crossed(&[&[line]])
}

/// An ellipse with a line from the foot of it to the right.
pub(in crate::model::figures::outlines) fn tape_data(_: &Ctx<'_>) -> Vec<Path> {
    crossed(&[&[((0.5, 1.0), (1.0, 1.0))]])
}
