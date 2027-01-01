//! A paste with no place on the page the shapes were copied from, once that page has lost the sheets they stood on: a Cut of the last shape of a sheet
//! takes the sheet away, and the paste puts the shape on what is left of the page.

use diacraft_doc::{Document, SheetRef};

use crate::draw::auto_size::auto_size_on;
use crate::draw::page_fit::{EDGE, sheet_steps};
use crate::draw::page_setup::geometry;
use crate::draw::read::Reader;
use crate::draw::route::P;

use super::super::Clipboard;

/// One direction of a page that may have lost sheets since shapes on it were copied, in drawing units.
struct Lost {
    /// How long the page was when they were copied, and how long it is.
    was: f64,
    now: f64,
    /// The length of a sheet.
    sheet: f64,
}

/// `by`, how far a paste of `clip` with no place moves the copies on page `page` of `doc`, where they were copied, so that they stand on the page: back by whole sheets, to the place they had on
/// their sheet, or as far as the page's edge where that is past its other one. Only a page with Auto Size on that has lost sheets since brings back copies whose shapes stood on it.
pub(crate) fn back_on_page(doc: &Document, page: u32, clip: &Clipboard, by: P) -> P {
    let taken = &clip.contents;
    let (reader, from) = (Reader::new(doc), Reader::new(&taken.from));
    if !auto_size_on(&reader, &SheetRef::Page(page)) {
        return by;
    }
    let (Ok(now), Ok(was), Some(sheet)) = (geometry(doc, &reader, page), geometry(&taken.from, &from, taken.page), sheet_steps(doc, page)) else {
        return by;
    };
    if (now.k - was.k).abs() > EDGE {
        return by;
    }
    let across = Lost { was: was.width, now: now.width, sheet: sheet.0 };
    let up = Lost { was: was.height, now: now.height, sheet: sheet.1 };
    let r = taken.bounds;
    (by.0 - back(&across, (r.x0, r.x1), by.0), by.1 - back(&up, (r.y0, r.y1), by.1))
}

/// How far copies of what stood from `low` to `high`, moved by `by`, go back to stand on the page.
fn back(lost: &Lost, (low, high): P, by: f64) -> f64 {
    let over = high + by - lost.now;
    if lost.now >= lost.was - EDGE || high > lost.was + EDGE || over <= EDGE {
        return 0.0;
    }
    let sheets = ((over - EDGE) / lost.sheet).ceil() * lost.sheet;
    if low + by - sheets >= -EDGE {
        sheets
    } else if high - low <= lost.now + EDGE {
        over
    } else {
        0.0
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/paste_scale/paste_back/tests.rs"]
mod tests;
