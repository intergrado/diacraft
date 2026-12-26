//! The colours of the shapes whose data changed, written again where no formula of DiaCraft's follows the change.

use diacraft_doc::{Cell, CellAddr, Document, Lookup, RowKey, SectionKey, ShapeRef, SheetRef};

use super::super::colour::{self, Kept};
use super::super::definition::{self, Definition, Item, ItemType};
use super::super::page::Definitions;
use super::super::{VALUE_ROW, value_row, watched};
use super::{source_of, value_rows};
use crate::draw::settle::settle_cells;
use crate::draw::{Problem, shape_mut};

/// Colours the shapes at `hosts` of a page again where their data asks for it. The colour of a shape that DiaCraft drew follows by its own formulas, and the icons.
pub(in crate::draw::data_graphic) fn follow_values(doc: &mut Document, page_id: u32, hosts: &[ShapeRef]) -> Result<(), Problem> {
    let mut written = Vec::new();
    let chosen: Vec<&ShapeRef> = hosts.iter().filter(|at| follows(doc, at)).collect();
    for at in chosen {
        let Some(definition) = definition_of(doc, at) else { continue };
        colour::restore(doc, page_id, at, Kept::Colours)?;
        written.extend(give_compared(doc, page_id, at, &definition.items)?);
        written.extend(colour::colour(doc, page_id, at, &definition.items)?);
    }
    if !written.is_empty() {
        settle_cells(doc, page_id, written)?;
    }
    Ok(())
}

/// Whether a change of the data of the shape at `at` is followed by writing its colours again: it has a row of DiaCraft's that works a value out (an expression, a text colour), or it holds
/// the colour rows of the reference, whose formulas call THEME with a colour, which the calculation cannot work out, so that they are drawn by their saved values until then.
fn follows(doc: &Document, at: &ShapeRef) -> bool {
    let Some(shape) = doc.shape(at) else { return false };
    let Some(section) = shape.sheet.section(&SectionKey::new("User", None)) else { return false };
    let works_out = section.rows.iter().any(|r| !r.del && r.name.as_deref().is_some_and(|n| n.starts_with(VALUE_ROW)));
    works_out || watched::holds_saved_rows(shape)
}

/// The definition the shape at `at` names, if the drawing has it.
fn definition_of(doc: &Document, at: &ShapeRef) -> Option<Definition> {
    let known = Definitions::of(doc.masters.iter());
    let master = known.named_by(doc.shape(at)?)?;
    definition::read(master)
}

/// Gives the shape at `at` each row that works out what a Color by Value item compares and that it has not: the colours DiaCraft writes read it, and a shape of a reference file has none.
/// → the cells written.
fn give_compared(doc: &mut Document, page_id: u32, at: &ShapeRef, items: &[Item]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let host = doc.shape(at).map(|shape| shape.id).ok_or_else(|| Problem::failed("the shape went away"))?;
    let listed = crate::draw::shapedata::read_at(doc, at)?.fields;
    let mut rows = Vec::new();
    for (n, item) in (1..).zip(items).filter(|(_, item)| item.kind == ItemType::ColorByValue) {
        if let Some((_, field)) = source_of(host, &value_row(n), &item.field, &listed) {
            rows.extend(value_rows(item, n, field, false, &listed));
        }
    }
    let mut written = Vec::new();
    for (row, formula) in rows {
        let addr = CellAddr::in_row("User", None, RowKey::name(&row), "Value");
        let shape = shape_mut(doc, page_id, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        if !matches!(shape.sheet.lookup(&addr), Lookup::Found(_)) {
            shape.counted_sheet().set_cell(&addr, Cell::with_formula(&formula, None))?;
            written.push((SheetRef::Shape(at.clone()), addr));
        }
    }
    Ok(written)
}
