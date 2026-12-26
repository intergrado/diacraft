//! The cells that make a connector one the VSDX application routes (`docs/commands/connectors.md` "Routed again elsewhere").
//!
//! A connector DiaCraft makes holds `ObjType` 2 and `GlueType` 2 as plain values (`connectors.rs`). One that lacks them, an `.odg` reader's with
//! `User.DiaCraftRoute`, is given them in a save across to a VSDX type and by a Save As of a drawing from a VSDX file (`across/onto.rs`), never by a
//! routing. A shape with no route marker, a fixed one-dimensional figure (`shapes.rs`), and an `ObjType` that holds 1, 2 or 4 or a formula are left
//! as they are; `GlueType` is written only where it reads 0 and holds no formula. DiaCraft's own routing reads neither cell.
//!
//! On the shape that is glued to, `GlueType` 8 says that no end is glued to the whole of it, only to its connection points. A row of a
//! class holds the 8 too and has no connection point ([`is_classifier_row`]): an end let go on it goes to its class (`connect/row_glue.rs`), and on one free on the page to the row.

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Shape, ShapeRef, SheetRef, Value};

use crate::draw::container::sheet_categories;
use crate::draw::obstacle::{ROUTABLE, flags_of, obj_kind};
use crate::draw::read::Reader;
use crate::draw::{Problem, require_shape_indexed};

/// The cell that says what layout and routing take a shape for.
pub(crate) const OBJ_TYPE: &str = "ObjType";

/// The cell that says what glue a one-dimensional shape may make.
pub(crate) const GLUE_TYPE: &str = "GlueType";

/// `GlueType` 2: dynamic glue, shape to shape, is allowed.
const DYNAMIC_GLUE: u8 = 2;

/// `GlueType` 8: other shapes are not glued to the whole of this one. A container, a lane and an expanded sub-process hold it.
const NO_WHOLE_GLUE: u8 = 8;

/// The categories of the rows of a classifier's list.
const CLASSIFIER_ROWS: [&str; 2] = ["Member", "Separator"];

/// What a connector of DiaCraft's lacks of the two cells: the `ObjType` it is to hold (the flags it reads and 2), and whether it is to hold `GlueType` 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lack {
    pub obj_type: u8,
    pub glue_type: bool,
}

/// Whether a `GlueType` of `value` keeps every end off the whole of its shape: it holds 8.
pub(crate) fn is_points_only(value: f64) -> bool {
    flags_of(value) & NO_WHOLE_GLUE != 0
}

/// Whether the sheet is a row of a class, on its class or free on the page: an attribute, an operation or the line between them. An end glued to the whole of one was seen to hold and
/// to follow it, whatever its `GlueType` says (M7).
pub(crate) fn is_classifier_row(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    sheet_categories(reader, sheet).iter().any(|word| CLASSIFIER_ROWS.iter().any(|row| word.eq_ignore_ascii_case(row)))
}

/// Whether the shape at `at` takes glue at its connection points only: by its `GlueType` ([`is_points_only`]), and it is no row of a class.
pub(crate) fn points_only_at(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    is_points_only(reader.number(&sheet, GLUE_TYPE)) && !is_classifier_row(reader, &sheet)
}

/// Whether an end is glued to shape `id` of `page` at its connection points only ([`points_only_at`]). A shape that is not there is none.
pub fn takes_points_only(doc: &Document, page: u32, id: u32) -> bool {
    require_shape_indexed(doc, page, id).is_ok_and(|at| points_only_at(&Reader::new(doc), &at))
}

/// Refuses, in words, to glue to the whole of shape `id` (at `at`) when it takes glue at its connection points only.
pub(crate) fn refuse_whole(reader: &Reader<'_>, id: u32, at: &ShapeRef) -> Result<(), Problem> {
    if points_only_at(reader, at) {
        return Err(Problem::bad(format!("shape {id} takes glue at its connection points only: name one, or give a place")));
    }
    Ok(())
}

/// The two cells of a connector DiaCraft makes: `ObjType` 2, routable, and `GlueType` 2, dynamic glue allowed.
pub(crate) fn new_cells() -> [(&'static str, Cell); 2] {
    [(OBJ_TYPE, plain(ROUTABLE)), (GLUE_TYPE, plain(DYNAMIC_GLUE))]
}

/// A plain whole number, as the cells of a byte hold it.
fn plain(n: u8) -> Cell {
    Cell::constant(Value::from_text(&n.to_string()))
}

/// The rule on the numbers alone: `obj_type` and `glue_type` are what the shape reads for each cell, and `*_formula` whether its own cell holds a formula. **`None`** when `ObjType` says
/// something already (flag 1, 2 or 4, read by mask) or holds a formula of its own; **else** the flags it holds with 2 (a group's 8 is kept, as keeps it), and
/// `GlueType` 2 where it reads 0 and holds no formula of its own.
pub(crate) fn lack(obj_type: f64, obj_formula: bool, glue_type: f64, glue_formula: bool) -> Option<Lack> {
    let flags = flags_of(obj_type);
    if obj_formula || !obj_kind(flags).undecided {
        return None;
    }
    Some(Lack { obj_type: flags | ROUTABLE, glue_type: !glue_formula && flags_of(glue_type) == 0 })
}

/// What the shape at `sheet` lacks: `None` for a shape that is not a connector of DiaCraft's (one-dimensional with the route marker), and for one that lacks nothing ([`lack`]).
pub(crate) fn lack_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<Lack> {
    if !reader.is_one_d(sheet) || !reader.is_routed(sheet) {
        return None;
    }
    let shape = match sheet {
        SheetRef::Shape(at) => reader.doc().shape(at)?,
        _ => return None,
    };
    let has_formula = |name: &str| shape.sheet.cell(name).is_some_and(|c| !matches!(c.formula, FormulaSlot::Absent));
    lack(reader.number(sheet, OBJ_TYPE), has_formula(OBJ_TYPE), reader.number(sheet, GLUE_TYPE), has_formula(GLUE_TYPE))
}

/// `shape` given what it lacks, as a writer is given it; `None` when its sheet takes no more cells (it is then written as it is).
pub(crate) fn dressed(shape: &Shape, lack: Lack) -> Option<Shape> {
    let mut own = Shape::clone(shape);
    let mut counted = own.counted_sheet();
    counted.set_cell(&CellAddr::direct(OBJ_TYPE), plain(lack.obj_type)).ok()?;
    if lack.glue_type {
        counted.set_cell(&CellAddr::direct(GLUE_TYPE), plain(DYNAMIC_GLUE)).ok()?;
    }
    Some(own)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/routable/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/routable/kani_proofs.rs"]
mod kani_proofs;
