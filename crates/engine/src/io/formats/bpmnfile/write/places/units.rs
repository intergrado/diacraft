//! The units of one page's diagram and its origin: the page's place is kept from an opened file, and a length is inches on paper times the units to the inch.

use diacraft_bpmn::write::model::{Bounds, Diagram};
use diacraft_doc::{CellAddr, RowKey, SheetRef};

use crate::bpmnfile::user_rows::{ORIGIN_X, ORIGIN_Y, RESOLUTION};
use crate::draw::Reader;

/// The units to the inch of a drawing that keeps none.
const DEFAULT_RESOLUTION: f64 = 96.0;

/// The units to the inch that a page can keep.
const LEAST_RESOLUTION: f64 = 1.0;
const MOST_RESOLUTION: f64 = 10_000.0;

/// The measures of one page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Units {
    /// How many units an inch of paper has.
    pub resolution: f64,
    /// Where the page's upper left corner is on the plane, in units.
    origin: (f64, f64),
    /// The page's size in its drawing units.
    size: (f64, f64),
    /// How many drawing units a paper inch is: 1 but on a page with a drawing scale.
    per_inch: f64,
}

impl Units {
    pub(super) fn of(reader: &Reader<'_>, page: u32) -> Units {
        let sheet = SheetRef::Page(page);
        let kept = |name: &str| {
            let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
            reader.is_set(&sheet, &addr).then(|| reader.addr_number(&sheet, &addr)).filter(|number| number.is_finite())
        };
        let resolution = kept(RESOLUTION).filter(|k| (LEAST_RESOLUTION..=MOST_RESOLUTION).contains(k)).unwrap_or(DEFAULT_RESOLUTION);
        let per_inch = finite(reader.units_per_inch(page));
        Units {
            resolution,
            origin: (kept(ORIGIN_X).unwrap_or(0.0), kept(ORIGIN_Y).unwrap_or(0.0)),
            size: (finite(reader.number(&sheet, "PageWidth")), finite(reader.number(&sheet, "PageHeight"))),
            per_inch: if per_inch > 0.0 { per_inch } else { 1.0 },
        }
    }

    /// A length of the page's drawing units in units of the diagram.
    pub(super) fn length(&self, drawing: f64) -> f64 {
        drawing / self.per_inch * self.resolution
    }

    /// A length of the diagram in units in the page's drawing units.
    pub(super) fn in_drawing(&self, length: f64) -> f64 {
        length / self.resolution * self.per_inch
    }

    /// A point of the page, y up, as the diagram has it, y down.
    pub(super) fn point(&self, (x, y): (f64, f64)) -> (f64, f64) {
        (self.origin.0 + self.length(x), self.origin.1 + self.length(self.size.1 - y))
    }

    /// The page itself on the plane.
    pub(super) fn page(&self) -> Bounds {
        Bounds { x: self.origin.0, y: self.origin.1, width: self.length(self.size.0), height: self.length(self.size.1) }
    }
}

/// Moves the whole diagram right and down, when a number of it is below 0, by the least whole number that makes each 0 or more.
pub(super) fn settle(diagram: &mut Diagram) {
    let (mut least_x, mut least_y) = (diagram.page.x, diagram.page.y);
    each_point(diagram, |x, y| {
        least_x = least_x.min(*x);
        least_y = least_y.min(*y);
    });
    let (dx, dy) = (shift_for(as_written(least_x)), shift_for(as_written(least_y)));
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    diagram.page.x += dx;
    diagram.page.y += dy;
    each_point(diagram, |x, y| {
        *x += dx;
        *y += dy;
    });
}

/// The whole number that brings `least` to 0 or more: 0 for one that is already.
fn shift_for(least: f64) -> f64 {
    if least < 0.0 { (-least).ceil() } else { 0.0 }
}

/// `place` as the file writes it, rounded to the nearest thousandth, for the writer rounds every number so.
fn as_written(place: f64) -> f64 {
    let thousandths = place * 1000.0;
    if thousandths.is_finite() { thousandths.round() / 1000.0 } else { place }
}

/// Every place of the shapes and edges of `diagram`: the corners of boxes and the points of edges.
fn each_point(diagram: &mut Diagram, mut visit: impl FnMut(&mut f64, &mut f64)) {
    for shape in &mut diagram.shapes {
        visit(&mut shape.bounds.x, &mut shape.bounds.y);
        if let Some(Some(label)) = &mut shape.label {
            visit(&mut label.x, &mut label.y);
        }
    }
    for edge in &mut diagram.edges {
        for (x, y) in &mut edge.points {
            visit(x, y);
        }
        if let Some(Some(label)) = &mut edge.label {
            visit(&mut label.x, &mut label.y);
        }
    }
}

/// `number`, or 0 where it is none.
pub(super) fn finite(number: f64) -> f64 {
    if number.is_finite() { number } else { 0.0 }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/places/units/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../../../kani-tests/crates/engine/src/io/formats/bpmnfile/write/places/units/kani_proofs.rs"]
mod kani_proofs;
