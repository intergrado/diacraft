//! Shape reports (0.2.6): a report reads the shapes of a page of one class and lists their text and Shape Data, and can place
//! the list on the page as a table. The commands are `report.list` and `report.run` (`cmd/report.rs`); a drop of a report master runs its
//! report and places nothing else (`cmd/shape.rs`); the window's Review > Shape Reports opens the Reports dialog over the same
//! commands.
//!
//! * [`defs`]: the built-in definitions, including the bill of materials grouped by master.
//! * [`scan`]: one bounded scan of a page.
//! * [`table`]: the table a run places.
//!
//! What is not built: definitions a person makes, changes, removes or browses for, a report written to a file (a workbook, a web page, XML),
//! subtotals and user-defined grouping or sorting.

mod defs;
mod scan;
mod table;

pub use defs::{
    ASSET_REPORT, Column, DOOR_SCHEDULE, EQUIPMENT_LIST, INSTRUMENT_LIST, MOVE_REPORT, Match, PIPELINE_LIST, REPORTS, Report, SPACE_REPORT, Section,
    Source, VALVE_LIST, WINDOW_SCHEDULE, find,
};
pub use scan::{MAX_CELL_CHARS, MAX_REPORT_COLUMNS, MAX_REPORT_ROWS, MAX_REPORT_SHAPES, REPORT_ROW, Scanned, nothing_matched, plain, scan};
pub use table::{CHAR_IN, FONT_PT, LINE_IN, Layout, MARGIN_IN, MAX_COLUMN_IN, MAX_LINES, MIN_COLUMN_IN, Placed, layout, place};
