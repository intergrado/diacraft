//! A double or triple line, whose bands are closer together than two pens of a tile.

use super::super::super::Figure;
use super::super::super::drawing::Drawing;
use super::{of_lines, point_of};
use crate::edit::geom::{P, distance, distance_to_segment};

/// How far apart the middles of two bands are drawn, in points of the tile: the pen, and a gap that is as clear as the pen is.
const APART: f64 = 3.4;
/// How far a point of the line may stand off the way from its one end to the other, of its length, for it to be straight.
const STRAIGHT: f64 = 1.0e-3;

/// A straight line that the page draws as two or three bands, and nothing else, as so many strokes that stand apart.
pub(super) fn apart(drawing: &Drawing<'_>, figure: &Figure) -> Option<Figure> {
    let ([part], [line], true) = (drawing.parts.as_slice(), figure.lines.as_slice(), figure.areas.is_empty()) else { return None };
    let (from, to) = (line.first()?, line.last()?);
    let long = distance(*from, *to);
    let is_straight = long > 0.0 && line.iter().all(|p| distance_to_segment(*p, *from, *to) <= STRAIGHT * long);
    let bands = part.item.dress.bands;
    if !is_straight || bands < 2 || part.item.dress.pattern != 1 {
        return None;
    }
    let step = APART * point_of(figure) / long;
    let aside: P = ((from.1 - to.1) * step, (to.0 - from.0) * step);
    let at = |band: u8, p: &P| {
        let off = f64::from(band) - f64::from(bands.saturating_sub(1)) / 2.0;
        (p.0 + aside.0 * off, p.1 + aside.1 * off)
    };
    of_lines((0..bands).map(|band| vec![at(band, from), at(band, to)]).collect())
}
