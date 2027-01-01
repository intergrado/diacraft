//! The three marks of an analysis diagram: the boundary, the control and the entity.
//!
//! Adapted from draw.io's `UmlBoundaryShape`, `UmlControlShape` and `UmlEntityShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph
//! Holdings Ltd and Copyright (c) 2006-2015, draw.io AG): the same points, as shares of the box. See `NOTICE` and `docs/provenance.md`.

use super::super::{Ctx, Disc, Inset, Path, Seg};
use super::pen::{ellipse, filled, stroked};
use super::through;
use crate::model::figures::lengths::Len;

pub(in crate::model::figures::outlines) fn boundary(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    // draw.io draws the upright and the stem as two strokes: a section each.
    let upright = Path::lines(&[((0.0, 0.25), (0.0, 0.75))]);
    let stem = Path::lines(&[((0.0, 0.5), (1.0 / 6.0, 0.5))]);
    let ring = ellipse((&(w * (1.0 / 6.0)), &Len::ZERO), (&(w * (5.0 / 6.0)), h));
    vec![upright, stem, filled(vec![ring])]
}

/// The label of a `umlBoundary` is right of its stem.
pub(in crate::model::figures::outlines) fn boundary_label(cx: &Ctx<'_>) -> Option<Inset> {
    let (w, _) = cx.sides();
    Some(Inset { left: &w * (1.0 / 6.0), top: Len::ZERO, right: Len::ZERO, bottom: Len::ZERO })
}

/// A circle with an arrow head on its top.
pub(in crate::model::figures::outlines) fn control(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = &cx.sides();
    let (tip_x, tip_y) = (&(w * 0.375), &(h * 0.1375));
    let far = &(w * 0.625);
    let upper = stroked(through(&[(tip_x, tip_y), (far, &Len::ZERO)]));
    let ring = ellipse((&Len::ZERO, &(h * 0.125)), (w, &(h * 0.875)));
    let lower = stroked(through(&[(tip_x, tip_y), (far, &(h * 0.25))]));
    vec![upper, filled(vec![ring]), lower]
}

pub(in crate::model::figures::outlines) fn control_label(cx: &Ctx<'_>) -> Option<Inset> {
    let (_, h) = cx.sides();
    Some(Inset { left: Len::ZERO, top: &h * 0.125, right: Len::ZERO, bottom: Len::ZERO })
}

/// A circle on a line.
pub(in crate::model::figures::outlines) fn entity(_: &Ctx<'_>) -> Vec<Path> {
    vec![filled(vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })]), Path::lines(&[((0.125, 1.0), (0.875, 1.0))])]
}
