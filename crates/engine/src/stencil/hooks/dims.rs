//! The menu items of a dimension: Set As Page Default and Revert To Page Default ([`page_default`]) and
//! Reset Text Position; and the drag of the handle that sets the distance of the lines of a baseline ([`control_drag_writes`], S-R10). The masters' figures and `User` rows are the family's (`family_drawing_aids/dims.rs`), which reads [`UNITS`] here.

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod form;
pub(crate) mod page_default;

pub(in crate::stencil) use page_default::{REVERT_TO_PAGE_DEFAULT, SET_PAGE_DEFAULT};

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef, Value};

use crate::draw::actions::Handler;
use crate::draw::{Problem, Reader, settle_pages};
#[cfg(feature = "stencil-tables")]
use crate::stencil::family_general::figure::Path;
use crate::stencil::{known_master, number_text};

/// The items of the Units row, in order (M10); the index of an item is the unit the text formulas read.
pub(in crate::stencil) const UNITS: &str =
    "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers";

/// The unit DiaCraft adds for a foot page's own units: feet with decimal inches.
pub(in crate::stencil) const FEET_DECIMAL_INCHES: u8 = 10;

/// The `User` row of a baseline that holds how far its lines stand apart.
pub(in crate::stencil) const LINE_STEP: &str = "LineStep";

/// The dimensions whose fifth handle is the height of their second line, a [`LINE_STEP`] above the fourth.
const BASELINES: [&str; 4] = [
    "dimensioning-architectural.horizontal-baseline",
    "dimensioning-architectural.vertical-baseline",
    "dimensioning-engineering.horizontal-baseline",
    "dimensioning-engineering.vertical-baseline",
];

/// The two multi-ordinates, whose first three handles are further ends as those of a baseline are.
const MULTI_ORDINATES: [&str; 2] = ["dimensioning-engineering.ordinate-multi-horizontal", "dimensioning-engineering.ordinate-multi-vertical"];

/// The handles of a set of dimensions that its tile shows past its end, one after the other.
const PAST_THE_END: [(&str, &str); 2] = [("Controls.Row_1", "Width*1.25"), ("Controls.Row_2", "Width*1.5")];

pub(in crate::stencil) const RESET_TEXT_POSITION: Handler =
    Handler { key: "reset_text_position", word: "reset_text_position", run: reset_text_position };

/// `path`, an extension line of a dimension, hidden while Extension Lines is `other_alone` (the choice that leaves the other line alone) or Neither (S-R9).
/// A value that is none of the four choices shows both lines. The family's figures and the frames of the uneven dimensions (`store/own_frames/uneven.rs`) both draw with it.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn extension_line(path: Path, other_alone: &str) -> Path {
    path.hidden_when(format!("OR(STRSAME(Prop.ExtensionLines,\"{other_alone}\"),STRSAME(Prop.ExtensionLines,\"Neither\"))"))
}

/// The cells that are set on the shape of the master `id` for the picture of its tile, and their formulas; none for most. **A set of dimensions has one line after its drop**, or one
/// leader, and its tile would be that of the single dimension: it shows the set with two of its handles past its end, as three.
pub fn tile_cells(id: &str) -> &'static [(&'static str, &'static str)] {
    if BASELINES.contains(&id) || MULTI_ORDINATES.contains(&id) { &PAST_THE_END } else { &[] }
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

fn missing(id: u32, page: u32) -> Problem {
    Problem::bad(format!("shape {id} is not on page {page}"))
}

/// The id of the built-in master of the shape at `at`.
fn master_of(doc: &Document, at: &ShapeRef) -> Option<&'static str> {
    doc.shape(at).and_then(|shape| shape.master).and_then(|master| known_master(doc.master(master)?)).map(|(_, spec)| spec.id)
}

/// The value of a cell of a sheet, as it is held or inherited.
fn held<'a>(doc: &'a Document, sheet: &SheetRef, addr: &CellAddr) -> Option<&'a Value> {
    Resolver::new(doc).resolve(sheet, addr)?.value.cell?.value.as_ref()
}

fn prop_text(doc: &Document, sheet: &SheetRef, row: &str) -> String {
    held(doc, sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn user_number(doc: &Document, sheet: &SheetRef, row: &str) -> f64 {
    Reader::new(doc).addr_number(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

/// The writes of a drag of the handle of the second line's height on a baseline, as a `sheet.set_cells` request; `None` for any other handle. The step takes the drag and the
/// handle keeps its formula, so the handle and all lines still go with the first line afterwards. The formula says the same to a program that reads `SETATREFEXPR`.
pub(super) fn control_drag_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, (_, up): (f64, f64)) -> Option<serde_json::Value> {
    if row != "Row_5" || !BASELINES.contains(&master) {
        return None;
    }
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
    let reader = Reader::new(doc);
    // A drawing may hold the master of an earlier release, which has no such row.
    if !reader.is_set(&sheet, &CellAddr::in_row("User", None, RowKey::name(LINE_STEP), "Value")) {
        return None;
    }
    let height = |row: &str| reader.addr_number(&sheet, &CellAddr::in_row("Control", None, RowKey::name(row), "Y"));
    let step = height(row) + up - height("Row_4");
    let write = serde_json::json!({"page": page, "id": id, "cell": format!("User.{LINE_STEP}"), "formula": format!("{} in", number_text(step))});
    step.is_finite().then(|| serde_json::json!({"writes": [write]}))
}

/// The formula of a cell of a sheet, as it is held or inherited.
fn formula_of(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    Resolver::new(doc).resolve(sheet, addr)?.formula.cell?.formula.text().map(str::to_owned)
}

/// The handle that the number of a dimension stands at: the one its text block reads. A master of an earlier release reads none, and its second handle is meant.
fn text_handle(doc: &Document, sheet: &SheetRef) -> Option<String> {
    formula_of(doc, sheet, &CellAddr::direct("TxtPinX"))?.strip_prefix("Controls.").map(str::to_owned)
}

/// Reset Text Position: the text handle back to its place, which the master says: the shape's own cells for it go. In a drawing of an earlier release, over the middle of the dimension line.
fn reset_text_position(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| missing(id, page))?;
    let handle = text_handle(doc, &SheetRef::Shape(at.clone()));
    let before = doc.clone();
    {
        let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
        let has_master = shape.master.is_some();
        let sheet = Arc::make_mut(&mut shape.sheet);
        let of = |row: &str, cell: &str| CellAddr::in_row("Control", None, RowKey::name(row), cell);
        match handle.filter(|_| has_master) {
            Some(row) => {
                for cell in ["X", "Y"] {
                    sheet.remove_cell(&of(&row, cell));
                }
            }
            None => {
                for (cell, text) in [("X", "Width*0.5"), ("Y", "Controls.Row_1.Y")] {
                    sheet.set_cell(&of("Row_2", cell), formula(text).with_unit("IN")).map_err(|e| Problem::failed(e.to_string()))?;
                }
            }
        }
    }
    settle_pages(doc, &before)
}
