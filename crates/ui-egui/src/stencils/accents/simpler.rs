//! The picture a tile shows in place of the drawing of its shape, where that has too much in it for the size of a tile, or lines too close together to be told apart.

mod bands;
mod row;
mod ticks;

use super::super::Figure;
use super::super::drawing::Drawing;
use super::{Accents, Pen, ROOM, crowd, letters};
use crate::edit::geom::{P, bounds_of};

/// The simpler picture of `drawing`, whose tile would show `figure` with `accents`; `None` where the drawing itself is read well enough. It never holds more than the shape does: fewer pieces of a long
/// row, the bands of a line farther apart, the ticks on a wire larger.
pub(super) fn simpler(drawing: &Drawing<'_>, figure: &Figure, accents: &Accents) -> Option<Figure> {
    if !figure.fills.is_empty() || !figure.marks.is_empty() || figure.pattern != 1 {
        return None;
    }
    let drawn = || bands::apart(drawing, figure).or_else(|| ticks::larger(figure)).or_else(|| letters::with_small_strokes(drawing, figure));
    let mut simple = drawn().or_else(|| row::first_pieces(figure, accents))?;
    if simple.accents.pen == Pen::Plain {
        simple.accents.pen = crowd::pen_of(&simple, &simple.accents);
    }
    Some(simple)
}

/// The length of a point of the tile of `figure`, in units of the figure.
fn point_of(figure: &Figure) -> f64 {
    let (_, (w, h)) = figure.shown();
    w.max(h) / ROOM
}

/// A figure of open `lines` alone, in the box round them.
pub(in crate::stencils) fn of_lines(lines: Vec<Vec<P>>) -> Option<Figure> {
    let (lo, hi) = bounds_of(lines.iter().flatten())?;
    let longest = (hi.0 - lo.0).max(hi.1 - lo.1);
    let fit = |p: &P| ((p.0 - lo.0) / longest, (p.1 - lo.1) / longest);
    (longest > 0.0).then(|| Figure {
        aspect: ((hi.0 - lo.0) / longest, (hi.1 - lo.1) / longest),
        lines: lines.iter().map(|line| line.iter().map(fit).collect()).collect(),
        pattern: 1,
        ..Figure::default()
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/simpler/tests.rs"]
mod tests;
