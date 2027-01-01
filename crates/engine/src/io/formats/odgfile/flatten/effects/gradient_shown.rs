//! The gradient a shape's fill is, for the writer to name in the shape's style: the rows of the shape, its master, its style or its theme, or a fill pattern of 25 to 40.

use std::mem::size_of;

use diacraft_doc::{CellAddr, Document, ShapeRef, SheetRef};
use diacraft_odg::{OutlineBoxes, ShownGradient};

use super::super::Work;
use crate::draw::Reader;
use crate::formatting::{GradientTarget, LookReader, look_gradient};
use crate::snap::geometry::{Budget, fill_boxes};

/// The cells and rows a gradient is read from: ten stops of three cells, and its layout.
const STEPS: u64 = 40;

/// What a walk reads the outlines of shapes with: one [`Budget`] of a page's size for all of them, so that no drawing makes the walk build more paths than that. A shape past it is told of no
/// outline, and the writer keeps its stops where they are.
pub(super) struct Outlines<'a> {
    sheets: Reader<'a>,
    budget: Budget,
}

impl<'a> Outlines<'a> {
    pub(super) fn new(doc: &'a Document) -> Outlines<'a> {
        Outlines { sheets: Reader::new(doc), budget: Budget::page() }
    }

    /// The boxes of the filled outline of `shape`, where its turn asks for them (`Stands::lay` of the writer).
    fn boxes(&mut self, shape: &ShapeRef) -> Option<OutlineBoxes> {
        fill_boxes(&self.sheets, shape, &mut self.budget).map(|boxes| OutlineBoxes {
            own: (boxes.own.width, boxes.own.height),
            upright: (boxes.upright.width, boxes.upright.height),
            shift: (boxes.shift.x, boxes.shift.y),
        })
    }
}

/// The gradient the fill of the shape `shape` is, `None` for any other fill. `outlines` reads the shape's outline, for a linear gradient.
pub(super) fn gradient_shown(
    look: &LookReader<'_, '_>,
    outlines: &mut Outlines<'_>,
    shape: &ShapeRef,
    work: &mut Work,
) -> Result<Option<ShownGradient>, String> {
    let at = &SheetRef::Shape(shape.clone());
    work.tick(2)?;
    let number = |name: &str| look.num(at, &CellAddr::direct(name), 0.0);
    let pattern = number("FillPattern").round();
    if pattern == 0.0 || (!(25.0..=40.0).contains(&pattern) && number("FillGradientEnabled") == 0.0) {
        return Ok(None);
    }
    work.tick(STEPS)?;
    let Some(gradient) = look_gradient(look, at, GradientTarget::Fill) else { return Ok(None) };
    let outline = if gradient.dir == 0 { outlines.boxes(shape) } else { None };
    Ok(Some(ShownGradient {
        outline,
        see_through: gradient
            .stops
            .first()
            .map(|stop| stop.transparency)
            .filter(|first| gradient.stops.iter().all(|stop| (stop.transparency - first).abs() < 1e-9))
            .map(|percent| percent / 100.0),
        dir: gradient.dir,
        angle: gradient.angle.to_radians(),
        stops: gradient
            .stops
            .iter()
            .map(|stop| ((u32::from(stop.colour.0) << 16) | (u32::from(stop.colour.1) << 8) | u32::from(stop.colour.2), stop.position))
            .collect(),
    }))
}

/// The bytes one takes in the map: its place, in a table that may be half empty, and its stops.
pub(super) fn bytes(gradient: &ShownGradient) -> u64 {
    let entry = 2 * size_of::<((u32, u32), ShownGradient)>();
    entry.saturating_add(gradient.stops.capacity().saturating_mul(size_of::<(u32, f64)>())) as u64
}
