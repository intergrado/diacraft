//! The outline of the stairs of a floor plan: a box, a line across at each step, a line along the middle and an arrow head at its right end.

use super::super::super::Path;
use super::{boxed, stroke, through};
use crate::model::figures::lengths::Len;

/// How far apart the lines across are, and how long the head of the arrow is, in px.
const STEP: f64 = 25.0;

/// The most lines across a stair has: a box of any width holds no more.
const MOST_STEPS: u32 = 400;

/// The paths of stairs in a frame of the sides `w` and `h`, `width` px wide. `shown` is the number of lines a shape that was opened has: a resize keeps them, and `None` counts them by
/// the width. A step past the end of a narrower box lies on its end.
pub(super) fn stairs((w, h): &(Len, Len), width: f64, shown: Option<usize>) -> Vec<Path> {
    let zero = &Len::ZERO;
    let steps = shown.map_or_else(|| steps_of(width), |n| u32::try_from(n).map_or(MOST_STEPS, |n| n.min(MOST_STEPS)));
    let mut paths = vec![boxed((zero, zero), (w, h))];
    if steps > 0 {
        let across = (1..=steps).flat_map(|i| {
            let x = Len::px(f64::from(i) * STEP).min(w);
            through(&[(&x, zero), (&x, h)])
        });
        paths.push(Path::new(false, true, across.collect()));
    }
    let (middle, back) = (&h.times(0.5), &w.minus(&Len::px(STEP)).max(zero));
    paths.push(stroke(&[(zero, middle), (w, middle)]));
    paths.push(stroke(&[(back, zero), (w, middle), (back, h)]));
    paths
}

/// How many lines a box `width` px wide holds: one at each step short of its end, at most [`MOST_STEPS`].
fn steps_of(width: f64) -> u32 {
    let past = (1..=MOST_STEPS).take_while(|i| f64::from(*i) * STEP < width - 1.0e-6).count();
    u32::try_from(past).unwrap_or(MOST_STEPS)
}
