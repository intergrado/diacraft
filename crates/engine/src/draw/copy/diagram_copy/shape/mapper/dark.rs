//! The save of a dark stand-in that the reader drew without its fill: the fill is the file's again, and a line
//! that was the reader's is not written.

use diacraft_doc::{Shape, SheetRef};

use super::Mapper;
use super::kept_name::{stand_in, user_text};
use super::paint::{self, gradient_stops, paint};

/// The `User` row of a dark stand-in (S-R13): `fill`, or `fill;line` where the reader gave it the line too.
const ROW: &str = "drawio_dark_stand_in";

/// A cell that is written as the stand-in the reader drew without its fill.
#[derive(Clone, Copy)]
pub(super) struct Dark {
    /// The line is the reader's, and as the reader set it.
    pub(super) line_taken: bool,
}

impl Dark {
    /// The shape `shape` at `sheet`, whose style so far is `style`, when it is such a cell: it goes back to the name it keeps, holds the row, and nobody gave it a fill.
    pub(super) fn of(mapper: &Mapper<'_, '_>, sheet: &SheetRef, shape: &Shape, style: &[(&'static str, String)]) -> Option<Dark> {
        let reader = mapper.reader;
        let mark = user_text(reader, sheet, ROW)?;
        let (name, _) = stand_in(reader, sheet)?;
        let by_name = shape.master.is_none() && style.iter().any(|(key, value)| *key == "shape" && *value == name);
        if !by_name || mapper.n(sheet, "FillPattern").round() != 0.0 {
            return None;
        }
        let colour = |cell: &str| paint(reader, sheet, cell);
        let line_taken = mark.split(';').any(|word| word == "line")
            && mapper.n(sheet, "LinePattern").round() == 1.0
            && colour("LineColor") == colour("FillForegnd");
        Some(Dark { line_taken })
    }
}

impl Mapper<'_, '_> {
    /// The fill keys of a dark stand-in: the colour, the gradient and the keys of its marks, that the reader kept without drawing them.
    pub(super) fn kept_fill(&mut self, sheet: &SheetRef, shape: &Shape, style: &mut Vec<(&'static str, String)>) {
        let mut of_stops = None;
        if gradient_stops(self.reader, sheet).is_empty() {
            style.extend(paint(self.reader, sheet, "FillForegnd").map(|colour| ("fillColor", colour)));
        } else {
            of_stops = self.gradient(sheet, shape, style);
        }
        paint::opacity(of_stops.unwrap_or_else(|| self.n(sheet, "FillForegndTrans")), "fillOpacity", style);
        self.kept_marks(sheet, style);
    }
}
