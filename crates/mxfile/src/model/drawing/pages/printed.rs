//! How draw.io prints a page with no drawing scale: the cells and the rows that say it on the page's sheet.

use diacraft_doc::{Cell, Sheet, Value};

use crate::model::passes::kit;
use crate::print_scale::PrintScale;

/// The margins of a print.
const MARGINS: [&str; 4] = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

/// The print scale of a page, and whether the file gives its format in full.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::model) struct Printed {
    pub(in crate::model) print: PrintScale,
    pub(in crate::model) given: bool,
}

impl Printed {
    /// Puts it on `sheet`. Sheets that lie edge to edge, as draw.io's do, share no band, so a page has no margins. A print scale other than 1 is the page's print zoom, and is kept for a
    /// save. The format that the file gives is kept too: it is the sheet that Auto Size grows the page by.
    pub(super) fn put_on(&self, sheet: &mut Sheet) {
        for name in MARGINS {
            sheet.cells.put(name, Cell::inches(0.0));
        }
        let [(scale_row, scale), (paper_row, paper)] = self.print.rows();
        if !self.print.is_one() {
            // All the digits: nine places leave little of the zoom of a page whose scale is 1,000.
            if let Some(zoom) = Value::from_number(self.print.zoom()) {
                for name in ["ScaleX", "ScaleY"] {
                    sheet.cells.put(name, Cell::constant(zoom.clone()));
                }
            }
            kit::user_row(sheet, scale_row, &scale);
        }
        if self.given || !self.print.is_one() {
            kit::user_row(sheet, paper_row, &paper);
        }
    }
}
