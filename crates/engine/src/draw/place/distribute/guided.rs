//! The guides that hold a distribution: one for each shape, the inner ones following the two outer ones (`docs/commands/shapes.md`
//! "Distributing"; ours for the formulas).
//!
//! Each shape is held to its guide by the cells of `snap/hold.rs`, and a hold it had on that axis is let go of. The first and the
//! last guide have numbers for their places and each guide between them a formula of those two that keeps its share of the way from the one to the
//! other, so moving an outermost guide moves, by recalculation, every guide between and the shape held to it. Each guide between them is locked across,
//! so that no drag, key or typed place takes it out of line. A shape that cannot be held (a line, a member of a group, a turned one whose outline is off the
//! guide, a guarded pin, or one a move lock kept off its guide) stays where it is and is listed, and its guide is still made.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value};

use super::{Along, Done, Layout, Way, spread};
use crate::draw::arrange::SAME_PLACE;
use crate::draw::{Problem, ShapesMoved, units_per_inch, write_cells};
use crate::snap::guides::{GuideInfo, add_guides};
use crate::snap::hold::{hold_each, holds_across};
use crate::snap::{Anchor, Axis, Hold};
use crate::stencil::number_text;

/// What a distribution with guides did.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Guided {
    /// The shapes that moved, and the shapes the move locks held.
    pub moved: ShapesMoved,
    /// The `ID`s of the guides made, in the order of the shapes along the axis.
    pub guides: Vec<u32>,
    /// The `ID`s of the shapes held to their guides.
    pub held: Vec<u32>,
    /// The `ID`s of the shapes that took part and are not held.
    pub loose: Vec<u32>,
}

/// Distributes the shapes `ids` of a page along `along` by `way` (see [`super::distribute_shapes`]) and adds the guides that hold them, their `ID`s above
/// `above` (the session's floor, `Session::id_floor`). Nothing is added when the page cannot take a guide for each shape.
pub(crate) fn distribute_with_guides(doc: &mut Document, page: u32, ids: &[u32], along: Along, way: Way, above: u32) -> Result<Guided, Problem> {
    let axis = if along == Along::Horizontal { Axis::X } else { Axis::Y };
    // Down the page the measuring is turned over: the guides' places are the keys with their sign changed, and the low edge is the top one.
    let sign = if along == Along::Horizontal { 1.0 } else { -1.0 };
    // What holds the shapes across the axis stays: the move may release a shape whole, and the holds are made again with the new ones.
    let across = if axis == Axis::X { Axis::Y } else { Axis::X };
    let kept = holds_across(doc, page, &ids.iter().copied().collect(), across);
    let Done { moved, layout } = spread(doc, page, ids, along, way)?;
    let anchor = match (way, along) {
        (Way::Low, Along::Horizontal) | (Way::High, Along::Vertical) => Anchor::Low,
        (Way::Middle | Way::Spacing, _) => Anchor::Middle,
        (Way::High, Along::Horizontal) | (Way::Low, Along::Vertical) => Anchor::High,
    };
    let k = units_per_inch(doc, page);
    let places: Vec<f64> = guide_lines(&layout, way).iter().map(|line| sign * line).collect();
    let ats: Vec<f64> = places.iter().map(|place| place / k).collect();
    let made = add_guides(doc, page, axis, &ats, above)?;
    hold_the_inner_guides(doc, page, axis, &places, &made)?;
    let mut pairs: Vec<(u32, Hold)> = layout.order.iter().zip(&made).map(|(s, g)| (s.id, Hold { guide: g.id, axis, anchor, line: g.at })).collect();
    let taking: HashSet<u32> = layout.order.iter().map(|s| s.id).collect();
    pairs.extend(kept.into_iter().filter(|(id, _)| taking.contains(id)));
    let held = hold_each(doc, page, &pairs)?.held;
    let loose = layout.order.iter().map(|s| s.id).filter(|id| !held.contains(id)).collect();
    Ok(Guided { moved, guides: made.iter().map(|g| g.id).collect(), held, loose })
}

/// Where the guides stand, in drawing units and in the turned-over measure of the layout: along the edges and the middles the guides stand at the lines the shapes
/// were put on; for equal gaps they stand at the middles of the boxes.
fn guide_lines(layout: &Layout, way: Way) -> Vec<f64> {
    if way != Way::Spacing {
        return layout.keys.clone();
    }
    layout.order.iter().zip(&layout.keys).map(|(shape, low)| low + shape.size() / 2.0).collect()
}

/// Gives each inner guide of `made` its pin as its share of the way between the two outer ones, with the value it holds, and locks it across. `places` is where
/// the guides stand, in drawing units, in the order of `made`, which down the page starts at the top: the lowest guide is then the last.
fn hold_the_inner_guides(doc: &mut Document, page: u32, axis: Axis, places: &[f64], made: &[GuideInfo]) -> Result<(), Problem> {
    let (Some(first), Some(last)) = (made.first().zip(places.first()), made.last().zip(places.last())) else { return Ok(()) };
    // The outer guides: the left one, or the lowest, and the other.
    let ((from, low), (to, high)) = if axis == Axis::X { (first, last) } else { (last, first) };
    let (cell, lock) = if axis == Axis::X { ("PinX", "LockMoveX") } else { ("PinY", "LockMoveY") };
    let span = high - low;
    let mut writes = Vec::with_capacity(made.len().saturating_mul(2));
    for (guide, &at) in made.iter().zip(places).skip(1).take(made.len().saturating_sub(2)) {
        let path = doc.find_shape(Owner::Page(page), guide.id).ok_or_else(|| Problem::failed("the guide went away"))?;
        let sheet = SheetRef::Shape(path);
        // With no span between the outer two there is no share to hold: the guide keeps the number it was made with.
        if span.abs() > SAME_PLACE {
            let (f, t, share) = (from.id, to.id, number_text((at - low) / span));
            let text = format!("Sheet.{f}!{cell}+(Sheet.{t}!{cell}-Sheet.{f}!{cell})*{share}");
            let edit = CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(&text)), value: Some(Value::from_text(&number_text(at))) };
            writes.push((sheet.clone(), CellAddr::direct(cell), edit));
        }
        writes.push((sheet, CellAddr::direct(lock), CellEdit::Value(Value::from_text("1"))));
    }
    write_cells(doc, writes)
}
