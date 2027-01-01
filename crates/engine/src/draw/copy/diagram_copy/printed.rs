//! The paper and the print scale of a written page that came from a `.drawio` file with a print scale. The page's rows hold what the file said, and the page itself how it
//! prints now, so a change of the printer paper, of the print zoom or of the size of the page is in the file and nothing else changes it.

use diacraft_doc::SheetRef;
use diacraft_mxfile::limits::{MAX_PAGE_SCALE, MIN_PAGE_SCALE};
use diacraft_mxfile::write::share;
use diacraft_mxfile::{PRINT_PAPER_ROW, PRINT_SCALE_ROW, PrintScale};
use diacraft_render::print::{Cut, Orientation, PrintSetup};

use super::PX;
use super::pages::Sheet;
use super::shape::user_text;
use crate::draw::auto_size::auto_size_on;
use crate::draw::page_setup::{PaperSetup, geometry};
use crate::draw::read::Reader;
use crate::drawiofile::printer_paper::printer_paper;

/// How far a page may be from a whole number of sheets and still be one, in px of the drawing.
const NEAR: f64 = 0.5;

/// The same as a share of the page: what the four decimals of a scale leave of it.
const NEAR_SHARE: f64 = 1.0e-4;

/// What a page is written with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Printed {
    /// The paper (`pageWidth`, `pageHeight`) and the print scale (`pageScale`).
    pub print: PrintScale,
    /// The sheets of it that the page takes, across and down.
    pub sheets: Pair,
}

/// A width and a height, or a count across and one down.
type Pair = (f64, f64);

/// What page `page` of the size and scale `sheet` is written with; `None` for a page that keeps no print scale of a file, or has a drawing scale.
///
/// The print scale is the file's while the print zoom is the one it gave, and else 1 over the zoom. The paper is the file's, or the printer paper when that is another or is held another
/// way, for a page of whole sheets, which is one that nobody gave another size, and for one that Auto Size keeps. A page of any other size is a paper of its own.
pub(super) fn printed(reader: &Reader<'_>, page: u32, sheet: &Sheet) -> Option<Printed> {
    if share(sheet.scale) != "1" {
        return None;
    }
    let at = SheetRef::Page(page);
    // (A page with a print scale of 1 has the row of its format alone.)
    let scale_row = user_text(reader, &at, PRINT_SCALE_ROW).unwrap_or_else(|| "1".to_owned());
    let held = PrintScale::from_rows(&scale_row, &user_text(reader, &at, PRINT_PAPER_ROW)?)?;
    let setup = PrintSetup::of(reader.doc(), page)?;
    let now = geometry(reader.doc(), reader, page).ok()?.paper;
    let from_zoom = 1.0 / zoom(&setup, &now, (sheet.width, sheet.height));
    let same = !from_zoom.is_finite() || share(from_zoom) == share(held.scale);
    // The zoom has all the digits of the file's scale.
    let opened = if same && from_zoom.is_finite() { from_zoom } else { held.scale };
    let scale = if same { opened } else { from_zoom.clamp(MIN_PAGE_SCALE, MAX_PAGE_SCALE) };
    let paper = paper_now(&now, held.paper);
    let size = (PX * sheet.width, PX * sheet.height);
    let of_sheets = [(held.paper, opened), (turned(held.paper), opened), (paper, opened), (paper, scale)];
    if auto_size_on(reader, &at) || of_sheets.into_iter().any(|(paper, scale)| whole_sheets(size, tile(paper, scale))) {
        let (width, height) = tile(paper, scale);
        return Some(Printed { print: PrintScale { scale, paper }, sheets: (sheets(size.0, width), sheets(size.1, height)) });
    }
    Some(Printed { print: PrintScale { scale, paper: (size.0 / scale, size.1 / scale) }, sheets: (1.0, 1.0) })
}

/// The zoom a page of `size` inches prints at: the one it is adjusted to, or the one that fits it to its sheets.
fn zoom(setup: &PrintSetup, paper: &PaperSetup, size: Pair) -> f64 {
    Cut::new((paper.width, paper.height), setup).usable().scale(size, setup)
}

/// The paper that a page prints on now, in px: `held`, the file's, while the page names no other and holds it the same way.
fn paper_now(now: &PaperSetup, held: Pair) -> Pair {
    let own = printer_paper(held.0, held.1).0;
    let other = now.known.filter(|paper| Some(paper.kind) != own);
    let size = other.map_or(held, |paper| (PX * paper.width, PX * paper.height));
    let way = if now.orientation_set { now.orientation } else { Orientation::of(held.0, held.1) };
    if Orientation::of(size.0, size.1) == way { size } else { turned(size) }
}

fn turned((width, height): Pair) -> Pair {
    (height, width)
}

/// The part of the drawing that a sheet of `paper` holds, in px.
fn tile(paper: Pair, scale: f64) -> Pair {
    (paper.0 * scale, paper.1 * scale)
}

/// Whether a page of `size` is a whole number of sheets each way.
fn whole_sheets(size: Pair, tile: Pair) -> bool {
    let whole = |length: f64, sheet: f64| (length - (length / sheet).round().max(1.0) * sheet).abs() <= NEAR + length * NEAR_SHARE;
    whole(size.0, tile.0) && whole(size.1, tile.1)
}

/// The sheets, each `sheet` px long, that a page of `length` px takes.
fn sheets(length: f64, sheet: f64) -> f64 {
    ((length - NEAR - length * NEAR_SHARE) / sheet).ceil().max(1.0)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/printed/tests.rs"]
mod tests;
