//! How draw.io prints a page with no drawing scale: the cells and the rows that say it on the page's sheet.

use diacraft_doc::{Cell, Sheet, Value};

use crate::model::passes::kit;
use crate::print_scale::PrintScale;

/// The margins of a print.
const MARGINS: [&str; 4] = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

/// The print scale of a page and whether the page takes more than one sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::model) struct Printed {
    pub(in crate::model) print: PrintScale,
    pub(in crate::model) several: bool,
}

impl Printed {
    /// Puts it on `sheet`. Sheets that lie edge to edge, as draw.io's do, share no band, so a page of several has no margins. A print scale other than 1 is the page's print zoom, and
    /// is kept with its paper for a save.
    pub(super) fn put_on(&self, sheet: &mut Sheet) {
        if self.several {
            for name in MARGINS {
                sheet.cells.put(name, Cell::inches(0.0));
            }
        }
        if self.print.is_one() {
            return;
        }
        // All the digits: nine places leave little of the zoom of a page whose scale is 1,000.
        if let Some(zoom) = Value::from_number(self.print.zoom()) {
            for name in ["ScaleX", "ScaleY"] {
                sheet.cells.put(name, Cell::constant(zoom.clone()));
            }
        }
        for (name, text) in self.print.rows() {
            kit::user_row(sheet, name, &text);
        }
    }
}
