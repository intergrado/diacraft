//! The box of a shape on the plane and the attributes of its shape: its own width and height about its middle, exchanged when it is turned by a quarter.

use std::f64::consts::{FRAC_PI_2, TAU};

use diacraft_bpmn::write::model::Bounds;
use diacraft_doc::{CellAddr, RowKey, ShapeRef, SheetRef};

use super::units::{Units, finite};
use crate::draw::{Reader, block_on_page, turn_on_page};

/// The least width and height of a box, in units.
const LEAST_SIDE: f64 = 1.0;

/// How near a turn is to a quarter or to none, radians.
const NEAR: f64 = 1e-6;

/// The upright box of the shape at `at` and whether the shape is turned.
pub(super) fn of_shape(reader: &Reader<'_>, units: &Units, at: &ShapeRef) -> (Bounds, bool) {
    let sheet = SheetRef::Shape(at.clone());
    let (width, height) = (finite(reader.number(&sheet, "Width")), finite(reader.number(&sheet, "Height")));
    let mut middle = reader.to_page(at, (width / 2.0, height / 2.0));
    if !(middle.0.is_finite() && middle.1.is_finite()) {
        middle = reader.parent_to_page(at, (finite(reader.number(&sheet, "PinX")), finite(reader.number(&sheet, "PinY"))));
    }
    let turn = turn_on_page(reader, at);
    let near = |a: f64| (turn - a).abs() <= NEAR;
    let turned = !(near(0.0) || near(TAU));
    let (width, height) = if near(FRAC_PI_2) || near(3.0 * FRAC_PI_2) { (height, width) } else { (width, height) };
    let (width, height) = (side(units, width), side(units, height));
    let (x, y) = units.point(middle);
    (Bounds { x: finite(x - width / 2.0), y: finite(y - height / 2.0), width, height }, turned)
}

/// A side of a box in units, at least one.
fn side(units: &Units, drawing: f64) -> f64 {
    finite(units.length(drawing.abs())).max(LEAST_SIDE)
}

/// Whether the lanes of the pool or the lane at `at` lie one above the other: its heading stands at its side, so that its block is taller than it is wide.
pub(super) fn lies_across(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let corners = block_on_page(reader, at);
    let extent = |pick: fn(&(f64, f64)) -> f64| {
        let values = corners.iter().map(pick);
        values.clone().fold(f64::NEG_INFINITY, f64::max) - values.fold(f64::INFINITY, f64::min)
    };
    extent(|p| p.1) > extent(|p| p.0)
}

/// Whether the shape at `at` is drawn open, as a container of what it holds.
pub(super) fn is_expanded(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let addr = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    let found = reader.resolver().resolve(&SheetRef::Shape(at.clone()), &addr);
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().trim() == "Container")).unwrap_or(false)
}

/// Whether the Shape Data row `row` of the shape at `at` says yes: a number that is not 0, or the word TRUE.
pub(super) fn says_yes(reader: &Reader<'_>, at: &ShapeRef, row: &str) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
    let words = reader.resolver().resolve(&sheet, &addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()));
    words.is_some_and(|value| value.text().eq_ignore_ascii_case("TRUE")) || reader.addr_number(&sheet, &addr) != 0.0
}
