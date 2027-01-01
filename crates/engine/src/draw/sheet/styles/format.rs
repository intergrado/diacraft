//! The looks a style is given: a formatting command's own writing of a shape that has the style, moved to the style's sheet.

use std::sync::Arc;

use diacraft_calc::CellAddress;
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Links, RowKey, Shape, ShapeRef, ShapeType, Sheet, SheetRef, WriteOrigin};

use super::{require_style, work_out};
use crate::draw::Problem;
use crate::formatting::{ShapeFormat, TextFormat, format_shapes, format_text};

/// Gives the style `id` the line and fill of `shape` and the letters and paragraphs of `text`: what formatting a shape that has the style and nothing of its own would write.
pub(crate) fn format_style(doc: &mut Document, id: u32, shape: Option<&ShapeFormat>, text: Option<&TextFormat>) -> Result<(), Problem> {
    require_style(doc, id)?;
    let before = doc.clone();
    let (mut scratch, page, probe) = probe_of(doc, id)?;
    if let Some(format) = shape {
        format_shapes(&mut scratch, page, &[probe], format)?;
    }
    if let Some(format) = text {
        format_text(&mut scratch, page, &[probe], None, format)?;
    }
    let held = probe_sheet(&scratch, page, probe).ok_or_else(|| Problem::failed("the style could not be formatted"))?;
    let writes = writes_of(id, held);
    if writes.is_empty() {
        return Ok(());
    }
    let written: Vec<CellAddress> = writes.iter().map(|(sheet, write)| CellAddress::new(sheet.clone(), write.addr.clone())).collect();
    doc.write_batch(writes).map_err(|refused| Problem::failed(format!("the write was refused: {refused}")))?;
    work_out(doc, &before, written)
}

/// What a window reads a style's looks from: a copy of the drawing whose first page holds one more shape that has the style and nothing of its own → the copy, the page and the shape.
pub fn sample_of(doc: &Document, id: u32) -> Option<(Document, u32, u32)> {
    require_style(doc, id).ok()?;
    probe_of(doc, id).ok()
}

/// A copy of the drawing whose first page holds one more shape, with no master and no cell of its own, that has the style → the copy, the page and the shape.
fn probe_of(doc: &Document, id: u32) -> Result<(Document, u32, u32), Problem> {
    let mut scratch = doc.clone();
    let page = scratch.pages.iter().next().map(|page| page.id).ok_or_else(|| Problem::failed("the drawing has no page"))?;
    let highest = crate::draw::page_stats(&scratch, page).map_or(0, |(highest, _)| highest);
    let probe = highest.checked_add(1).ok_or_else(|| Problem::failed("the page has no room for a new shape"))?;
    let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(probe) };
    Arc::make_mut(&mut shape.sheet).links = Links { line: Some(id), fill: Some(id), text: Some(id) };
    let at = scratch.pages.iter().position(|held| held.id == page).ok_or_else(|| Problem::failed("the drawing has no page"))?;
    let held = scratch.pages.get_mut(at).ok_or_else(|| Problem::failed("the drawing has no page"))?;
    Arc::make_mut(held).shapes.push(Arc::new(shape));
    Ok((scratch, page, probe))
}

fn probe_sheet(scratch: &Document, page: u32, probe: u32) -> Option<&Sheet> {
    let found: Option<ShapeRef> = scratch.find_shape(diacraft_doc::Owner::Page(page), probe);
    found.and_then(|at| scratch.shape(&at)).map(|shape| &*shape.sheet)
}

/// Every cell the probe holds of its own, as a write of the style's sheet.
fn writes_of(id: u32, sheet: &Sheet) -> Vec<(SheetRef, CellWrite)> {
    let write =
        |addr: CellAddr, cell: &Cell| (SheetRef::Style(id), CellWrite { addr, edit: CellEdit::Cell(cell.clone()), origin: WriteOrigin::Automation });
    let mut writes: Vec<(SheetRef, CellWrite)> =
        (&sheet.cells).into_iter().map(|(name, cell)| write(CellAddr::direct(name.as_str()), cell)).collect();
    for section in &sheet.sections {
        for (name, cell) in &section.cells {
            writes.push(write(CellAddr::in_section(section.name.as_str(), section.ix, name.as_str()), cell));
        }
        for row in &section.rows {
            let key = row.name.clone().map(RowKey::Name).or_else(|| row.ix.map(RowKey::Ix));
            let Some(key) = key else { continue };
            for (name, cell) in &row.cells {
                writes.push(write(CellAddr::in_row(section.name.as_str(), section.ix, key.clone(), name.as_str()), cell));
            }
        }
    }
    writes
}
