//! A `draw:glue-point` element of a file written again with its shape, by a save into a file that lacks the shape.

use std::collections::HashMap;

use diacraft_doc::{RawAttrs, Row};

use super::said::{way_out, word_direction};
use super::{Frames, Said, Wanted, element_id, row_as_read, said_by, wanted_text};
use crate::read::values::units::percent;
use crate::read::{by_percent, place_said};
use crate::write::elements::geometry::{GlueFrame, GluePoint, GlueRow, point_of};
use crate::write::markup::emit::Pfx;

/// How far from the place of its row an element of the file may be read and still say it, inches.
const NEAR: f64 = 1e-6;

/// What a save writes for an element of the file.
#[derive(Debug, PartialEq)]
pub(crate) enum Again {
    /// The element, as the file had it.
    AsItWas,
    /// This one: the row is another than the element made, or its place in the box is.
    Anew(String),
    /// None: the row was taken away.
    Gone,
    /// None, though the shape has the row: no element can say where it is.
    Unsaid,
}

/// The rows of a shape's `Connection` section, by their numbers, and the points of those whose place an element can say, in the box `frame`.
pub(crate) struct Rows<'r> {
    pub rows: HashMap<usize, &'r Row>,
    pub points: &'r [GlueRow],
    pub frame: &'r GlueFrame,
    /// Whether the box is the one the elements of the file were measured in, by what else is known of the shape.
    pub stands: bool,
    /// Whether the shape is a line, whose percentages are read along it and not in the box.
    pub is_line: bool,
}

impl Rows<'_> {
    /// What is written for the element of the file whose attributes are `attrs`. One that made no row, by its number, is written as it was.
    pub(crate) fn again(&self, attrs: &RawAttrs, pfx: &Pfx) -> Again {
        let Some(id) = element_id(attrs).filter(|id| *id >= 4 && *id < diacraft_doc::MAX_ROWS_PER_SECTION) else { return Again::AsItWas };
        let Some(row) = self.rows.get(&id) else { return Again::Gone };
        let Some(point) = point_of(self.points, id) else { return Again::Unsaid };
        let said = said_by(attrs);
        let as_read = row_as_read(row, id);
        if as_read && self.stands || self.says(&said, (row, point), as_read) {
            return Again::AsItWas;
        }
        let frames = Frames { now: self.frame, was: Some(self.frame) };
        wanted_text(pfx, false, Wanted { id, point, said: as_read.then_some(&said) }, &frames).map_or(Again::Unsaid, Again::Anew)
    }

    /// Whether an element that says `said` is read as `point` in the box. A row that is not to the last digit `as_read`, as the engine works out the row of a line anew, may have been given
    /// a way out that the element does not say.
    fn says(&self, said: &Said, (row, point): (&Row, &GluePoint), as_read: bool) -> bool {
        let is_there = match (percent(&said.x), percent(&said.y)) {
            (Some(x), Some(y)) if self.is_line => {
                let (of_x, of_y) = by_percent(x, y);
                let is = |cell: &str, formula: &str| row.cells.get(cell).is_some_and(|cell| cell.formula.text() == Some(formula));
                is("X", &of_x) && is("Y", &of_y)
            }
            _ => {
                let (w, h) = self.frame.size;
                let place = place_said((&said.x, &said.y, said.align.as_deref()), self.frame.size, self.frame.place);
                place.is_some_and(|(x, y)| (x - point.x * w).abs() <= NEAR && (y - point.y * h).abs() <= NEAR)
            }
        };
        // (A word that names no side goes with the shape however it is turned.)
        let way = said.way.as_deref().filter(|word| word_direction(word).is_some());
        let goes_there = |word| way_out(point, Some(said), &Frames { now: self.frame, was: Some(self.frame) }) == word;
        is_there && way.map_or(as_read || point.way.is_none(), goes_there)
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/glue/again/tests.rs"]
mod tests;
