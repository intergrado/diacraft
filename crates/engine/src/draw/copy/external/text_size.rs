//! The size of the text box that a pasted text makes: the words are measured as they are drawn, after the shape has its text and its formats.

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, OperandMode, TextToLay, text_to_lay};
use diacraft_doc::{Document, Owner};
use diacraft_fonts::FontDb;
use diacraft_text::{BlockFormat, Note, Run, lay_out};

use super::MOST_WIDTH;
use crate::draw::PageSetup;

/// The room given to the longest line beyond its words, in paper inches, so that the rounding of a cell does not break it.
const HAIR: f64 = 1e-5;

/// The width and height, in drawing units, of the text box `id` on `page`: as wide as its longest line as it is drawn and as high as its lines, with the
/// margins of its block, and at least one letter wide. A line longer than the greatest width, [`MOST_WIDTH`] or four fifths of the page's width, is broken
/// there, and the height is that of the lines after the break, at most four fifths of the page's. `None` for words that cannot be measured.
pub(super) fn measured_box(doc: &Document, page: u32, id: u32, setup: &PageSetup) -> Option<(f64, f64)> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let options = EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() };
    let TextToLay { runs, mut block, fonts, scale } = text_to_lay(doc, &at, &options, &Budget::default())?;
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    block.height = None;
    let unbroken = lay_out(&runs, &block, None, &fonts);
    let words = if unbroken.drawn_reach > 0.0 { unbroken.drawn_reach } else { one_letter(&runs, &block, &fonts) };
    let widest = (0.8 * setup.width).clamp(1.0, MOST_WIDTH);
    let width = (words + block.left_margin + block.right_margin + HAIR).min(widest);
    let laid = lay_out(&runs, &block, Some(width), &fonts);
    if is_cut(&unbroken.notes) || is_cut(&laid.notes) {
        return None;
    }
    let tallest = (0.8 * setup.height).max(crate::stencil::TEXT_BOX_HEIGHT);
    let height = (laid.size.height + block.top_margin + block.bottom_margin).min(tallest);
    Some((width / scale, height / scale))
}

/// How wide one letter is in the format of the text's first run: a box whose text draws nothing is at least as wide.
fn one_letter(runs: &[Run], block: &BlockFormat, fonts: &FontDb) -> f64 {
    let letter: Vec<Run> = runs.first().map(|first| Run::new("x", Arc::clone(&first.char), Arc::clone(&first.para))).into_iter().collect();
    lay_out(&letter, block, None, fonts).drawn_reach
}

/// Whether a layout left out some of the words, so that its size is not theirs.
fn is_cut(notes: &[Note]) -> bool {
    notes.iter().any(|note| matches!(note, Note::Truncated { .. } | Note::RunsCut { .. } | Note::LinesCut { .. } | Note::BadNumber))
}
