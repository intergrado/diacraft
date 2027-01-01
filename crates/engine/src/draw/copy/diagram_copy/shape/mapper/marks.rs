//! The keys that a save writes for a fill pattern of lines or dots: the file's own where they still give the pattern, and else the
//! pattern's.

use diacraft_doc::{Shape, SheetRef};
use diacraft_mxfile::style::{FILL_MARKS_ROW, FillMarks, Key};

use super::{Mapper, user_text};

impl Mapper<'_, '_> {
    /// Puts the keys of the marks of the fill pattern `pattern` of the shape at `sheet` in `style`. A shape is counted when its pattern has no keys, and when its color behind the
    /// marks is lost.
    pub(super) fn fill_marks(&mut self, sheet: &SheetRef, shape: &Shape, pattern: f64, style: &mut Vec<(&'static str, String)>) {
        let row = user_text(self.reader, sheet, FILL_MARKS_ROW);
        let marks = (2u8..=24).find(|code| (f64::from(*code) - pattern).abs() < 0.5).and_then(|code| {
            let width = self.page.paper.px(self.n(sheet, "LineWeight"));
            row.as_deref().and_then(FillMarks::of_row).filter(|kept| kept.pattern(width) == code).or_else(|| FillMarks::of_pattern(code))
        });
        let Some(marks) = marks else {
            self.count("drawio_write_fill_pattern", shape);
            return;
        };
        style.extend(marks.pairs().map(|(key, value)| (key, value.to_owned())));
        if self.n(sheet, "FillBkgndTrans") < 1.0 {
            self.count("drawio_write_fill_pattern", shape);
        }
    }

    /// Puts the line's width beside keys of marks in `style`, for a shape with no line: draw.io takes the gap and the thickness of the marks from it all the same (S-R69).
    pub(super) fn width_of_marks(&self, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
        if style.iter().any(|(key, _)| *key == Key::FillStyle.name()) {
            style.push(("strokeWidth", self.page.paper.number(self.page.paper.px(self.n(sheet, "LineWeight")))));
        }
    }

    /// Puts the keys that the shape at `sheet` keeps of a fill of marks in `style`, for a fill that the reader did not draw.
    pub(super) fn kept_marks(&self, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
        let row = user_text(self.reader, sheet, FILL_MARKS_ROW);
        if let Some(marks) = row.as_deref().and_then(FillMarks::of_row) {
            style.extend(marks.pairs().map(|(key, value)| (key, value.to_owned())));
        }
    }
}
