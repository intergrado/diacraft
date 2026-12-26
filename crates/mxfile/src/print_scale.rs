//! draw.io's print scale and paper of a page, as a page of the model keeps them.
//!
//! `pageScale` says how much of the drawing one sheet of the paper holds: at 2 a sheet holds twice its own width and height, printed at half the size. It measures nothing on the page. The
//! model's page holds the part of the drawing that the sheets take and the print zoom, 1 over `pageScale`, and two `User` rows keep what the file said, so that a save says it again.

use crate::limits::{MAX_PAGE_PX, MAX_PAGE_SCALE, MIN_PAGE_PX, MIN_PAGE_SCALE};
use crate::write::selection::{number, share};

/// The `User` row of a page's sheet that holds a `.drawio` file's print scale: nothing on the page is measured by it.
pub static PRINT_SCALE_ROW: &str = "drawio_print_scale";

/// The `User` row of a page's sheet that holds the paper of a `.drawio` file, `pageWidth` and `pageHeight` in px with a space between, beside [`PRINT_SCALE_ROW`].
pub static PRINT_PAPER_ROW: &str = "drawio_paper";

/// The print scale and the paper of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrintScale {
    /// `pageScale`: how much of the drawing a sheet holds, as a multiple of the paper.
    pub scale: f64,
    /// `pageWidth` and `pageHeight`: the paper in px.
    pub paper: (f64, f64),
}

impl PrintScale {
    /// Whether a file says the print scale as 1, which a page of the model does not keep: it prints at its own size.
    pub fn is_one(&self) -> bool {
        share(self.scale) == "1"
    }

    /// The print zoom: how large a length of the drawing is on the paper.
    pub fn zoom(&self) -> f64 {
        1.0 / self.scale
    }

    /// The rows that keep it: the name of each and its text, with the decimals a file has.
    pub fn rows(&self) -> [(&'static str, String); 2] {
        [(PRINT_SCALE_ROW, share(self.scale)), (PRINT_PAPER_ROW, format!("{} {}", number(self.paper.0), number(self.paper.1)))]
    }

    /// The print scale that the texts of [`PRINT_SCALE_ROW`] and [`PRINT_PAPER_ROW`] say; `None` for texts that say none a file may hold.
    pub fn from_rows(scale: &str, paper: &str) -> Option<PrintScale> {
        let within = |text: &str, least: f64, most: f64| text.parse::<f64>().ok().filter(|n| (least..=most).contains(n));
        let (width, height) = paper.split_once(' ')?;
        Some(PrintScale {
            scale: within(scale, MIN_PAGE_SCALE, MAX_PAGE_SCALE)?,
            paper: (within(width, MIN_PAGE_PX, MAX_PAGE_PX)?, within(height, MIN_PAGE_PX, MAX_PAGE_PX)?),
        })
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mxfile/src/print_scale/tests.rs"]
mod tests;
