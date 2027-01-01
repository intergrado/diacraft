//! How high a cell of a table must be for its words: the paddings, the lines and the space between paragraphs, as the file's program draws them.
//!
//! A line is the ascent and the descent of the tallest letters in it, rounded to pixels of 1/600 inch and counted in hundredths of a millimetre (R9 of the rules for tables of OpenDocument
//! drawings). The line height of its paragraph scales it or replaces it, and the larger of the two margins stands between paragraphs.

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, OperandMode, TextToLay, text_to_lay};
use diacraft_doc::{Document, ShapeRef};
use diacraft_fonts::{Face, FontStyle};
use diacraft_text::{CharFormat, Laid, Line, ParaFormat, Run, lay_out, style};

/// The hundredths of a millimetre in an inch, and the pixels of 1/600 inch that letters are rounded to in it.
const PER_INCH: f64 = 2540.0;
const PIXELS_PER_INCH: f64 = 600.0;

/// The run that holds a character, going forward with the lines of a cell.
struct RunAt<'a> {
    runs: &'a [Run],
    index: usize,
    start: usize,
    end: usize,
    loaded: bool,
}

impl<'a> RunAt<'a> {
    fn new(runs: &'a [Run]) -> Self {
        Self { runs, index: 0, start: 0, end: 0, loaded: false }
    }

    /// The run that holds the character `at`, and the last run for a place past the end.
    fn at(&mut self, at: usize) -> Option<&'a Run> {
        let runs = self.runs;
        if at < self.start {
            self.index = 0;
            self.start = 0;
            self.end = 0;
            self.loaded = false;
        }
        while let Some(run) = runs.get(self.index) {
            if !self.loaded {
                crate::tally::draw::run_looked_at();
                self.end = self.start.saturating_add(run.text.chars().count());
                self.loaded = true;
            }
            if at < self.end {
                return Some(run);
            }
            self.start = self.end;
            self.index = self.index.saturating_add(1);
            self.loaded = false;
        }
        runs.last()
    }
}

/// The height, in paper inches, that the cell `at` needs for its words when it is `width` drawing units wide, with the hundredth of a millimetre the file's program adds. `None` for a cell
/// whose words cannot be measured.
pub(crate) fn of(doc: &Document, at: &ShapeRef, width: f64) -> Option<f64> {
    let options = EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() };
    let TextToLay { runs, block, fonts, scale } = text_to_lay(doc, at, &options, &Budget::default())?;
    // Vertical words run down the cell: they make no row higher.
    if block.text_direction != 0 {
        return None;
    }
    let width = width * scale;
    let laid = lay_out(&runs, &block, Some(width), &fonts);
    let paragraphs = paragraph_formats(&runs, &laid);
    let mut total = 0.0;
    let mut last: Option<usize> = None;
    let mut empty_runs = RunAt::new(&runs);
    for line in &laid.lines {
        let para = paragraphs.get(line.paragraph).map(Arc::as_ref);
        let base = line_height(line, &mut empty_runs, &fonts)?;
        let height = match para.map(|para| para.sp_line) {
            Some(share) if share < 0.0 => base * -share,
            Some(length) if length > 0.0 => (length * PER_INCH).round(),
            _ => base,
        };
        if last.is_some_and(|previous| previous != line.paragraph) {
            let after = last.and_then(|previous| paragraphs.get(previous)).map_or(0.0, |para| para.sp_after);
            total += (after.max(para.map_or(0.0, |para| para.sp_before)) * PER_INCH).round();
        }
        total += height;
        last = Some(line.paragraph);
    }
    let paddings = (block.top_margin * PER_INCH).round() + (block.bottom_margin * PER_INCH).round();
    let need = (paddings + total + 1.0) / PER_INCH;
    need.is_finite().then_some(need)
}

/// The paragraph format of each paragraph of `laid`, from the run that holds the paragraph's first character.
fn paragraph_formats(runs: &[Run], laid: &Laid) -> Vec<Arc<ParaFormat>> {
    let mut at = RunAt::new(runs);
    let mut formats: Vec<Arc<ParaFormat>> = Vec::new();
    for line in &laid.lines {
        if line.paragraph < formats.len() {
            continue;
        }
        let Some(run) = at.at(line.chars.start) else { break };
        formats.resize(line.paragraph.saturating_add(1), Arc::clone(&run.para));
    }
    formats
}

/// The height of one line at 100%, in hundredths of a millimetre.
fn line_height(line: &Line, runs: &mut RunAt<'_>, fonts: &diacraft_fonts::FontDb) -> Option<f64> {
    let (mut ascent, mut descent) = (0.0_f64, 0.0_f64);
    let mut take = |face: &Face, size: f64| {
        let pixels = ((size * PER_INCH).round() * PIXELS_PER_INCH / PER_INCH).round();
        ascent = ascent.max((face.ascent_share() * pixels).round());
        descent = descent.max((face.descent_share() * pixels).round());
    };
    for run in &line.runs {
        take(&run.face, run.size);
    }
    // A line with no letters has the letter size of the run it stands in.
    if line.runs.is_empty() {
        let run = runs.at(line.chars.start)?;
        take(&fonts.pick(&run.char.font, face_style(&run.char)), run.char.size);
    }
    Some(((ascent + descent) * PER_INCH / PIXELS_PER_INCH).round())
}

fn face_style(format: &CharFormat) -> FontStyle {
    FontStyle { bold: format.style & style::BOLD != 0, italic: format.style & style::ITALIC != 0 }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/tables/need/tests.rs"]
mod tests;
