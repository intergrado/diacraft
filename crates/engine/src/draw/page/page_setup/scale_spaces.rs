//! The page's spacing cells keep their length on paper when its drawing scale changes: a length in drawing units is the space on paper times the drawing units to a
//! paper inch, so a change of that ratio scales every value the page reads as a drawing-unit length by the same factor.

use diacraft_doc::{CellAddr, Document, Sheet, SheetRef};

use super::{Put, SAME};
use crate::draw::MAX_COORD;
use crate::draw::read::Reader;
use crate::draw::routing::{DEFAULT_LINE_TO_LINE, DEFAULT_LINE_TO_NODE};

/// The layout's spacing cells. Their readers (`relayout::current` and `routing::layout_length`) count a default on paper, so a default needs no cell on the page.
const LAYOUT_CELLS: [&str; 4] = ["AvenueSizeX", "AvenueSizeY", "BlockSizeX", "BlockSizeY"];

/// The clearance cells with the default their reader takes in drawing units when no sheet holds one.
const CLEARANCE_CELLS: [(&str, f64); 4] = [
    ("LineToNodeX", DEFAULT_LINE_TO_NODE),
    ("LineToNodeY", DEFAULT_LINE_TO_NODE),
    ("LineToLineX", DEFAULT_LINE_TO_LINE),
    ("LineToLineY", DEFAULT_LINE_TO_LINE),
];

/// The spacing cells of page `page`, with the value each keeps when the drawing scale changes from `old_k` to `new_k` drawing units to a paper inch.
/// A value the page held with a number keeps its unit; a value written as a new cell takes `drawing_unit`.
pub(super) fn scaled(doc: &Document, page: u32, old_k: f64, new_k: f64, drawing_unit: &'static str) -> Vec<Put> {
    let factor = scale_factor(old_k, new_k);
    if factor == 1.0 {
        return Vec::new();
    }
    let Some(page_sheet) = doc.page(page).map(|page| page.sheet.as_ref()) else {
        return Vec::new();
    };
    let reader = Reader::new(doc);
    let sheet = SheetRef::Page(page);
    let mut puts = Vec::new();
    for name in LAYOUT_CELLS {
        if let Some(put) = layout_put(&reader, &sheet, page_sheet, name, factor, drawing_unit) {
            puts.push(put);
        }
    }
    for (name, default) in CLEARANCE_CELLS {
        if let Some(put) = clearance_put(&reader, &sheet, page_sheet, name, default, factor, drawing_unit) {
            puts.push(put);
        }
    }
    puts
}

/// How much a drawing-unit length grows when the scale changes: `new_k / old_k`, `1.0` when the ratio does not change or is no usable number.
fn scale_factor(old_k: f64, new_k: f64) -> f64 {
    if !(old_k.is_finite() && old_k > 0.0 && new_k.is_finite() && new_k > 0.0) {
        return 1.0;
    }
    let factor = new_k / old_k;
    if factor.is_finite() && factor > 0.0 && (factor - 1.0).abs() > SAME { factor } else { 1.0 }
}

/// A scaled value within what a cell takes: finite, above 0 and no more than [`MAX_COORD`].
fn scaled_value(base: f64, factor: f64) -> Option<f64> {
    if !(base.is_finite() && base > 0.0) {
        return None;
    }
    let value = base * factor;
    (value.is_finite() && value > 0.0 && value <= MAX_COORD).then_some(value)
}

/// A length the page holds itself, or the one its layout reader takes: from a style or the root in drawing units, else its default counted on paper (which needs nothing).
fn layout_put(reader: &Reader<'_>, sheet: &SheetRef, page_sheet: &Sheet, name: &'static str, factor: f64, drawing_unit: &'static str) -> Option<Put> {
    if let Some(cell) = page_sheet.cell(name) {
        if cell.owns_formula() {
            return None;
        }
        let base = cell.value.as_ref().and_then(|value| value.number())?;
        return scaled_value(base, factor).map(|value| Put::kept(name, value));
    }
    let base = reader.number(sheet, name);
    if base.is_finite() && base > 0.0 {
        return scaled_value(base, factor).map(|value| Put::scale(name, value, drawing_unit));
    }
    None
}

/// A clearance cell the page holds, else the value its clearance reader takes: an inherited number, or its drawing-unit default, scaled to keep its paper length.
fn clearance_put(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    page_sheet: &Sheet,
    name: &'static str,
    default: f64,
    factor: f64,
    drawing_unit: &'static str,
) -> Option<Put> {
    if let Some(cell) = page_sheet.cell(name) {
        if cell.owns_formula() {
            return None;
        }
        let base = cell.value.as_ref().and_then(|value| value.number())?;
        return scaled_value(base, factor).map(|value| Put::kept(name, value));
    }
    let value = reader.number(sheet, name);
    let set = reader.is_set(sheet, &CellAddr::direct(name));
    let usable = value.is_finite() && (value > 0.0 || (value == 0.0 && set));
    let base = if usable { value } else { default };
    scaled_value(base, factor).map(|scaled| Put::scale(name, scaled, drawing_unit))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/page_setup/scale_spaces/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/page/page_setup/scale_spaces/kani_proofs.rs"]
mod kani_proofs;
