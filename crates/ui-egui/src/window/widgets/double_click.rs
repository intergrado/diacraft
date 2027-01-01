//! A double click on a row or a cell.

use egui::Response;

/// How long after a click another counts as a double click, in seconds: the same as Windows and the Mac.
pub(crate) const DOUBLE_CLICK_SECS: f64 = 0.5;

/// Whether `resp` was double-clicked. egui counts the clicks that are close in time as one run, wherever they land, so a double click soon after a press on another control is the end of a
/// triple click: it is a double click here all the same.
pub(crate) fn is_double_click(resp: &Response) -> bool {
    resp.double_clicked() || resp.triple_clicked()
}
