//! Whether a shape is drawn in rows of dots alone, which show no outline on a tile.

use super::super::drawing::{Drawing, Part, Slot};
use super::super::tile_ends::{dashes, is_dotted};
use crate::edit::geom::{P, bounds_of, distance};

/// The share of a line that one straight step of it takes, for the line to have a straight stretch: the side of a square is a quarter of its outline.
const STRAIGHT: f64 = 0.24;
/// The height of a flat outline, of its length: a rectangle with no height is a line.
const FLAT: f64 = 1.0e-3;

/// Whether every line of `drawing` is a row of dots and one of them has a straight stretch. **Rows of dots show no outline on a tile**, so such a shape is drawn whole, with the thin pen. A dotted
/// circle is seen as one, and so is a line by itself: these keep their dots.
pub(super) fn is_rows_of_dots(drawing: &Drawing<'_>) -> bool {
    let lines: Vec<&Part<'_>> = drawing.parts.iter().filter(|part| matches!(part.slot, Slot::Area(_) | Slot::Line(_))).collect();
    let has_dots = |part: &Part<'_>| part.ink.line && dashes(part.item.dress.pattern).is_some_and(is_dotted);
    let is_one_line = matches!(lines.as_slice(), [one] if matches!(one.slot, Slot::Line(_)) || is_flat(one.path));
    !lines.is_empty() && !is_one_line && lines.iter().all(|part| has_dots(part)) && lines.iter().any(|part| has_straight_stretch(part.path))
}

/// Whether a level or an upright line holds the whole of `path`.
fn is_flat(path: &[P]) -> bool {
    bounds_of(path).is_some_and(|(lo, hi)| (hi.0 - lo.0).min(hi.1 - lo.1) <= FLAT * (hi.0 - lo.0).max(hi.1 - lo.1))
}

fn has_straight_stretch(path: &[P]) -> bool {
    let steps = || path.iter().zip(path.iter().skip(1)).map(|(a, b)| distance(*a, *b));
    steps().fold(0.0, f64::max) > STRAIGHT * steps().sum::<f64>()
}
