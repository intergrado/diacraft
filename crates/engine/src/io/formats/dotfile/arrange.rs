//! The page, and where things stand on it: a file's own layout is kept, and a graph without one is laid out by Re-Layout Page's flowchart style
//! and the page fitted round it.

use std::sync::Arc;

use diacraft_doc::{Document, Sheet};
use diacraft_dot::look::{Direction, FileLayout, GraphLook, Routes};
use diacraft_layout::Direction as Flow;

use super::edges::lines;
use crate::draw;
use crate::graphpage::NoMemory;
use crate::graphpage::arrange::{Arranged, Drawn, Flowing, MARGIN, lay_out, part, route, to_margins, within, work_out};
use crate::graphpage::cells::put;
use crate::stencil::{length, plain};

/// `DrawingSizeType` of a page whose size is its own and no paper's.
const CUSTOM_SIZE: f64 = 3.0;

/// Places what `doc` holds, works every value out and routes the connectors that have no path, within `room` bytes for the drawing and the work.
pub(super) fn arrange(doc: &mut Document, look: &GraphLook, drawn: &Drawn, room: u64) -> Result<Arranged, NoMemory> {
    let Some(page) = doc.pages.get(0).map(|page| page.id).filter(|_| doc.pages.get(0).is_some_and(|page| !page.shapes.is_empty())) else {
        return Ok(Arranged::default());
    };
    if let (Some(layout), Some(held)) = (look.layout.as_ref(), doc.pages.get_mut(0).map(Arc::make_mut)) {
        size_page(Arc::make_mut(&mut held.sheet), layout);
    }
    within(doc, room, |doc| {
        if look.layout.is_none() {
            // The fit that follows the layout carries so many shapes and no more: a page past that stands at its margins from the start.
            to_margins(doc, page, drawn, MARGIN);
        }
        work_out(doc, page)?;
        Some(if look.layout.is_some() {
            let left_unrouted = route(doc, page, &drawn.unrouted);
            part(doc, page, &drawn.bundles);
            Arranged { left_unrouted, refused: None }
        } else {
            lay_out(doc, page, &flowing(look), drawn)
        })
    })
}

/// Gives the page the size of the file's layout, at one to one.
fn size_page(sheet: &mut Sheet, layout: &FileLayout) {
    let (width, height) = layout.page_size();
    put(sheet, "PageWidth", length(width.max(draw::MIN_PAGE_INCHES)));
    put(sheet, "PageHeight", length(height.max(draw::MIN_PAGE_INCHES)));
    put(sheet, "DrawingSizeType", plain(CUSTOM_SIZE));
}

/// How the graph asks to be laid out.
fn flowing(look: &GraphLook) -> Flowing {
    Flowing { direction: ranks(look.direction), gaps: look.gaps, lines: lines(look.routes), straight_bends: look.routes == Routes::Polyline }
}

/// The way the ranks of a graph of `direction` follow each other.
pub(super) fn ranks(direction: Direction) -> Flow {
    match direction {
        Direction::TopToBottom => Flow::TopToBottom,
        Direction::LeftToRight => Flow::LeftToRight,
        Direction::BottomToTop => Flow::BottomToTop,
        Direction::RightToLeft => Flow::RightToLeft,
    }
}
