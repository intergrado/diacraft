//! The printer paper of a draw.io page: the paper that its `pageWidth` and `pageHeight` are, held the way they are, so that the page prints on
//! the sheets that draw.io prints it on.

use diacraft_doc::{Cell, CellAddr, Document, SheetRef};
use diacraft_mxfile::PageUnits;
use diacraft_render::print::{Orientation, PAPERS};

use super::paper::is_entry;

/// The sizes, in px, that the table of papers would miss or name an envelope for: draw.io's own of A2, B4, B5 and Executive, and the ISO B4 that DiaCraft writes. Each with its code.
const FIRST: [((f64, f64), u32); 5] =
    [((1654.0, 2336.0), 66), ((980.0, 1390.0), 42), ((984.25, 1389.76), 42), ((690.0, 980.0), 34), ((700.0, 1000.0), 7)];

/// The code of the paper `width` by `height` px (100 to the inch) and the way it is held, each side within 1 px of the paper's; `None` for a size that is no paper a page prints on.
pub(crate) fn printer_paper(width: f64, height: f64) -> Option<(u32, Orientation)> {
    let known = PAPERS.iter().map(|paper| ((paper.width * 100.0, paper.height * 100.0), paper.kind));
    let (_, kind) = FIRST.into_iter().chain(known).find(|(size, _)| is_entry(width, height, *size))?;
    Some((kind, Orientation::of(width, height)))
}

/// Gives each page of `doc` the paper that `pages`, the reader's entries in the drawing's order, say it is on. A page with a drawing scale of DiaCraft's and one on a paper that no code
/// names keep the paper they have.
pub(crate) fn set_papers(doc: &mut Document, pages: &[PageUnits]) {
    let papers: Vec<(u32, (u32, Orientation))> = doc
        .pages
        .iter()
        .zip(pages)
        .filter(|(_, said)| !said.scaled)
        .filter_map(|(page, said)| said.paper.and_then(|(width, height)| Some((page.id, printer_paper(width, height)?))))
        .collect();
    for (page, (kind, way)) in papers {
        if let Some(mut sheet) = doc.counted_mut(&SheetRef::Page(page)) {
            for (name, value) in [("PaperKind", f64::from(kind)), ("PrintPageOrientation", way.print_code())] {
                // A page that takes no cell prints on the paper of a page that names none.
                sheet.set_cell(&CellAddr::direct(name), Cell::number(value)).ok();
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/printer_paper/tests.rs"]
mod tests;
