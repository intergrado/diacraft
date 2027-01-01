//! The fixed lengths of a one-dimensional master on a US page: what its connection points and its handles hold, as far along as its length goes.

use super::{Handle, MM_PER_INCH, Pen};
use crate::stencil::maths::SameMaths;
use crate::stencil::meta::Units;
use crate::stencil::model::{us_sizes, word_places};

/// The ratios of the US box to the metric one for the fixed lengths of a one-dimensional master: its connection points and its handles.
pub(super) fn ratios(pen: &Pen) -> (f64, f64) {
    if pen.units != Units::Us || pen.facts.id.starts_with("ee-transmission-paths-classic.") || pen.facts.id == "com-ole.interface" {
        return (1.0, 1.0);
    }
    let facts = pen.facts;
    let metric = facts.metric_inches();
    let us = us_sizes::box_of(facts.id, metric.1).or(facts.us_in.map(|(long, high, _)| (long, high))).unwrap_or(metric);
    let row = us_sizes::of(facts.id);
    if let Some((vx, vy)) = facts.vector_mm
        && crate::stencil::store::link_frame::of(facts.id)
            .is_some_and(|link| matches!(link.frame, crate::stencil::store::link_frame::Frame::Run | crate::stencil::store::link_frame::Frame::Drawn))
    {
        let metric_end = (vx / MM_PER_INCH, vy / MM_PER_INCH);
        let length = vx.same_hypot(vy);
        let us_end = row.and_then(|row| row.run).unwrap_or_else(|| {
            let long = row.map_or(us.0, |row| row.width);
            if length > 1.0e-9 { (vx / length * long, vy / length * long) } else { metric_end }
        });
        return line_ratios(metric_end, us_end);
    }
    line_ratios(metric, us)
}

/// [`crate::stencil::box_ratios`] for a line, which has a length on one axis alone: what stands off it goes with that length.
fn line_ratios(metric: (f64, f64), us: (f64, f64)) -> (f64, f64) {
    let (x, y) = crate::stencil::box_ratios(metric, us);
    let flat = |of: f64| of.abs() < 1.0e-9;
    if flat(metric.1) && flat(us.1) {
        (x, x)
    } else if flat(metric.0) && flat(us.0) {
        (y, y)
    } else {
        (x, y)
    }
}

/// The lengths in inches of handle `at` of a one-dimensional master, in the row `row`: its own lengths times the ratios `(x, y)`. A handle that moves the words keeps a length that lies outside
/// the frame, for its letters are as large on both pages.
pub(super) fn handle(pen: &Pen, row: &str, at: usize, handle: &Handle, (x, y): (f64, f64)) -> (f64, f64) {
    let tip = pen.tips.get(at).copied().unwrap_or_default();
    if !(word_places::moves_the_words(tip) || matches!(row, "TextPosition" | "StartTxt" | "EndTxt")) {
        return (handle.x * x, handle.y * y);
    }
    let (long, high) = pen.facts.metric_inches();
    (kept_outside(handle.x, x, long), kept_outside(handle.y, y, high))
}

/// `length` times `ratio` where it lies on the side of length `side`, else as it is. The spec writes its lengths to four decimals.
fn kept_outside(length: f64, ratio: f64, side: f64) -> f64 {
    if length < 0.0 || length > side + 1.0e-3 { length } else { length * ratio }
}
