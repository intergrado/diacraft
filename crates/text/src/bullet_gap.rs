//! Where the first line's words start behind a bullet.

use crate::breaking::{EPS, next_step};

/// How far from the bullet's start the words start where there is no stop to go to, in inches.
const NO_STOP_GAP: f64 = 0.25;

/// How far from the bullet's start the first line's words start, in inches. `start` is the bullet's left edge and `ind_left` where the later lines start,
/// both from the text area's left edge (its right edge in a right-to-left paragraph). `width` is the bullet's width, `after` the row's `TextPosAfterBullet`
/// and `default_tab` the block's `DefaultTabStop`. An `after` above 0 is the distance. At 0 or less the words start at the next stop right of the bullet's
/// start: `ind_left` or a whole multiple of `default_tab`, the paragraph's own tab stops not among them. A bullet that reaches past that stop goes on to the
/// next one at or after its end, and with no stop to go to the distance is a quarter of an inch. The words never stand inside the bullet.
#[must_use]
pub fn bullet_gap(start: f64, width: f64, after: f64, ind_left: f64, default_tab: f64) -> f64 {
    if after > 0.0 {
        return after.max(width);
    }
    let end = start + width;
    // The nearest stop right of `pen`: `ind_left`, or a default step.
    let stop_past = |pen: f64| {
        let indent = (ind_left > pen + EPS).then_some(ind_left);
        next_step(pen, default_tab).into_iter().chain(indent).reduce(f64::min)
    };
    // The bullet may end on its stop: the stop at or after its end is the one past a hair before it.
    let stop = stop_past(start).and_then(|near| if near + EPS >= end { Some(near) } else { stop_past(end - 2.0 * EPS) });
    stop.map_or(NO_STOP_GAP, |stop| stop - start).max(width)
}
