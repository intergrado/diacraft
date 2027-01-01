//! Where a mark stands at one end of a line: the way it points back from its tip, and how much of the line is cut off under it.

use kurbo::{ParamCurve as _, Vec2};

use super::stretch::{Stretch, point_before};
use super::{Art, CustomEnd, NO_LENGTH, Request, aim, unit};

/// How far inside the back of an opaque solid mark the shaft stops, in units of `S`.
const SEAM_OVERLAP: f64 = 0.1;

/// A numbered mark at one end of a line: its art, its unit `S`, the way it points back from its tip, and how much of the line is cut off under it.
#[derive(Clone, Copy)]
pub(super) struct Seat<'a> {
    pub(super) art: &'a Art,
    pub(super) unit: f64,
    pub(super) back: Vec2,
    pub(super) cut: f64,
}

/// The seat of `art` at one end of `line` (`from_start`: at its start), which leaves the tip in the way `tangent`. On a curved last row the mark is
/// aimed along the curve; a straight one and a mark that stops at the vertex take the tangent. On a line cut along its path the mark points
/// from the place the line is cut to its tip.
pub(super) fn seat<'a>(art: &'a Art, line: &[Stretch], from_start: bool, tangent: Vec2, request: &Request, along_the_path: bool) -> Seat<'a> {
    let unit = unit(if from_start { request.begin_size } else { request.end_size }, request.weight);
    let stop = stop_distance(art, unit, request);
    let (back, cut) = if along_the_path {
        (along_back(line, from_start, stop).unwrap_or(tangent), stop)
    } else {
        aim::aim(line, from_start, art.stop * unit, stop).map_or((tangent, stop), |a| (a.back, a.cut))
    };
    Seat { art, unit, back, cut }
}

/// The way the end of a master points back from its tip, and how far it cuts its line: on a curve along the chord to where the line stops, as the ends of the list lie, and else along the
/// tangent at the tip. On a line cut along its path it points from the place the line is cut to its tip.
pub(super) fn seat_custom(custom: &CustomEnd, line: &[Stretch], from_start: bool, tangent: Vec2, along_the_path: bool) -> (Vec2, f64) {
    if along_the_path {
        return (along_back(line, from_start, custom.trim).unwrap_or(tangent), custom.trim);
    }
    let aimed = aim::aim(line, from_start, custom.trim, custom.trim);
    aimed.map_or((tangent, custom.trim), |a| (a.back, a.cut))
}

/// The way a mark points back from its tip on a line cut along its path: from the place one stop before the tip (the other end when the line is
/// shorter than the stop) straight to the tip; `None` for a stop of none, which leaves the mark along the tangent.
fn along_back(line: &[Stretch], from_start: bool, stop: f64) -> Option<Vec2> {
    if stop <= 0.0 {
        return None;
    }
    let tip = if from_start { line.first()?.seg.start() } else { line.last()?.seg.end() };
    let base = point_before(line, from_start, stop)?;
    let back = base - tip;
    let far = back.hypot();
    (far > NO_LENGTH).then(|| back / far)
}

/// How far from its vertex the shaft is cut, in paper inches.
fn stop_distance(art: &Art, s: f64, request: &Request) -> f64 {
    if art.stop <= 0.0 {
        return 0.0;
    }
    // A mark whose rearmost part is hollow and a see-through line stop exactly at the table's stop; an opaque solid mark is overlapped by a
    // tenth of `S`.
    let overlap = if art.solid_back() && !request.see_through { SEAM_OVERLAP } else { 0.0 };
    ((art.stop - overlap) * s).max(0.0)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/line/ends/seat/tests.rs"]
mod tests;
