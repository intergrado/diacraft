//! The printer paper of a draw.io page: the paper that its `pageWidth` and `pageHeight` are, held the way they are, so that the page prints on
//! the sheets that draw.io prints it on.

use diacraft_doc::{Cell, CellAddr, Document, SheetRef};
use diacraft_mxfile::PageUnits;
use diacraft_render::print::Orientation;

use super::paper::is_entry;
use crate::draw::put_row;
use crate::graphpage::paper::paper_of;

/// The sizes, in px, that the table of papers would miss or name differently: draw.io's own of A2, B4, B5 and Executive. Each with its code.
const FIRST: [((f64, f64), u32); 4] = [((1654.0, 2336.0), 66), ((980.0, 1390.0), 42), ((690.0, 980.0), 34), ((700.0, 1000.0), 7)];

/// A page's paper: its code, when its size is a paper, and the way it is held.
pub(crate) type PrinterPaper = (Option<u32>, Orientation);

/// The code of the paper `width` by `height` px (100 to the inch), when it is one, and the way it is held, each side within 1 px of the paper's.
pub(crate) fn printer_paper(width: f64, height: f64) -> PrinterPaper {
    if let Some((_, kind)) = FIRST.into_iter().find(|(size, _)| is_entry(width, height, *size)) {
        return (Some(kind), Orientation::of(width, height));
    }
    paper_of(width * 0.01, height * 0.01)
}

/// Gives each page of `doc` the paper that `pages`, the reader's entries in the drawing's order, say it is on, and says how it grows: by itself on a paper that
/// a code names, and on any other format with `DrawingResizeType` 2 and the row that keeps it on. A page with a drawing scale of DiaCraft's keeps what it has.
pub(crate) fn set_papers(doc: &mut Document, pages: &[PageUnits]) {
    let papers: Vec<(u32, Option<PrinterPaper>)> = doc
        .pages
        .iter()
        .zip(pages)
        .filter(|(_, said)| !said.scaled)
        .map(|(page, said)| (page.id, said.paper.map(|(width, height)| printer_paper(width, height))))
        .collect();
    for (page, paper) in papers {
        let by_row = matches!(paper, Some((None, _)));
        if let Some(mut sheet) = doc.counted_mut(&SheetRef::Page(page)) {
            // A page that takes no cell prints on the paper of a page that names none.
            if let Some((kind, way)) = paper {
                if let Some(kind) = kind {
                    sheet.set_cell(&CellAddr::direct("PaperKind"), Cell::number(f64::from(kind))).ok();
                }
                sheet.set_cell(&CellAddr::direct("PrintPageOrientation"), Cell::number(way.print_code())).ok();
            }
            sheet.set_cell(&CellAddr::direct("DrawingResizeType"), Cell::number(if by_row { 2.0 } else { 1.0 })).ok();
        }
        if by_row {
            put_row(doc, page);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/printer_paper/tests.rs"]
mod tests;
