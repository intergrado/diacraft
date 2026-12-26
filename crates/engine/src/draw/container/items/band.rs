//! Where a classifier list takes an arriving shape: its box, and the band below it, whose depth is a length of the screen.

use super::hold::Hold;
use super::way::Way;
use super::{EPS, way_of};
use crate::draw::container::page::{Page, Rect};
use crate::snap::{DEFAULT_ZOOM, takes_zoom};

/// The depth of the band below a classifier whose items run down that joins a shape, in screen points at the zoom of the gesture: the reference's band is a length of the screen, and 22
/// is DiaCraft's choice. At 100 % zoom a paper inch is [`DEFAULT_ZOOM`] points.
const BAND_POINTS: f64 = 22.0;

/// Where a classifier list takes an arriving shape: its box and the band below it (a drop, a move and a duplicate), or its box alone (a paste).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Zone {
    /// The box and the band below it, at `zoom` screen points to a paper inch.
    BoxAndBand {
        zoom: f64,
    },
    BoxOnly,
}

/// The depth of the band at `zoom` screen points to a paper inch, in the drawing units of a page that has `k` of them to a paper inch. A zoom that a snap refuses counts as 100 %.
pub(super) fn band_depth(k: f64, zoom: f64) -> f64 {
    let depth = BAND_POINTS / if takes_zoom(zoom) { zoom } else { DEFAULT_ZOOM };
    if k.is_finite() && k > 0.0 { depth * k } else { depth }
}

/// How far below the bottom edge of `b` the point is when it is in the band `depth` deep there: strictly between the left and right edges, more than nothing and at most `depth` down.
pub(super) fn band_below(b: &Rect, depth: f64, (x, y): (f64, f64)) -> Option<f64> {
    let below = b.y0 - y;
    (x > b.x0 + EPS && x < b.x1 - EPS && below > EPS && below <= depth + EPS).then_some(below)
}

/// How the classifier `list`, whose box is `b`, holds `point`, if it does: in the box, or, where `zone` says so, in the band below it for a list whose items run down. `b` and `point` are
/// in the list's frame (`items/turn.rs`).
pub(super) fn hold_of(page: &Page<'_>, list: u32, b: &Rect, point: (f64, f64), zone: Zone) -> Option<Hold> {
    if b.contains(point) {
        return Some(Hold { band: false, measure: b.area() });
    }
    let Zone::BoxAndBand { zoom } = zone else { return None };
    let below = band_below(b, band_depth(page.k, zoom), point)?;
    (way_of(page, list) == Way::Down).then_some(Hold { band: true, measure: below })
}
