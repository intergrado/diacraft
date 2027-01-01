//! Lays out the text of shapes of one drawing as the renderer does, for a command that fits words to their blocks (see [`with_text_measurer`](crate::with_text_measurer)).

use diacraft_fonts::FontDb;
use diacraft_text::{Laid, Run, ends_lines_beside_ideograph, lay_out};

use crate::cells::read::Cx;

use super::{MAX_BLOCK_CHARS, TextFit, block_format, build_runs, text_of};

/// Lays out the text of shapes of one drawing as the renderer does, for a command that fits words to their blocks (see [`with_text_measurer`](crate::with_text_measurer)).
pub struct TextMeasurer<'x, 'a, 'c> {
    pub(super) cx: &'x Cx<'a, 'c>,
    pub(super) fonts: &'x FontDb,
}

impl TextMeasurer<'_, '_, '_> {
    /// How the text of the shape at `at` lies in its block, with the `Size` (paper inches) of each `Character` row in `sizes` taken from there. `scale` takes a drawing unit to a
    /// paper inch. `None` for a shape that shows no text.
    pub fn fit(&self, at: &diacraft_doc::ShapeRef, sizes: &[(u32, f64)], scale: f64) -> Option<TextFit> {
        let cx = self.cx;
        cx.reads_shape(at);
        let text = text_of(cx, at)?;
        let sheet = crate::cells::read::sheet_of(at);
        let (runs, chars, cut) = build_runs(cx, &sheet, &text, None, sizes, MAX_BLOCK_CHARS, None);
        if chars == 0 {
            return None;
        }
        let (width, height) = (cx.num(&sheet, "TxtWidth") * scale, cx.num(&sheet, "TxtHeight") * scale);
        let block = block_format(cx, &sheet, height.is_finite().then_some(height));
        let laid = lay_out(&runs, &block, width.is_finite().then_some(width), self.fonts);
        Some(TextFit { overflow: laid.overflow || cut, broken_word: breaks_a_word(&runs, &laid, block.whole_words) })
    }
}

/// Whether `c` is an ideograph or a Hangul syllable, which end a line wherever they stand under the places of a label that keeps its words whole.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..)
}

/// Whether a line of a paragraph ends between two characters of one word. A line holds the spaces at its end, so a break at a space is not one. Nor is a break that
/// the mark of a soft hyphen shows, but one at a soft hyphen that had no room for its mark is. Nor is a break beside an ideograph where the language of the run
/// before it ends lines there; `whole_words` says the label takes the places that keep its words whole.
fn breaks_a_word(runs: &[Run], laid: &Laid, whole_words: bool) -> bool {
    let chars: Vec<(char, &str)> = runs.iter().flat_map(|run| run.text.chars().map(|c| (c, run.char.line_lang.unwrap_or(&run.char.lang)))).collect();
    laid.lines.windows(2).any(|pair| {
        let [above, below] = pair else { return false };
        let at = below.chars.start;
        // The last character that shows on the line: a soft hyphen does where its mark is drawn.
        let shown = |c: &&(char, &str)| c.0 != '\u{AD}' || above.hyphenated;
        let last = chars.get(above.chars.clone()).unwrap_or(&[]).iter().rev().find(shown);
        let (Some(&(last, lang)), Some(&(first, _))) = (last, chars.get(at)) else { return false };
        let places_end_here = if whole_words { unspaced(last) || unspaced(first) } else { ends_lines_beside_ideograph(last, first, lang) };
        above.paragraph == below.paragraph && above.chars.end == at && last.is_alphanumeric() && first.is_alphanumeric() && !places_end_here
    })
}
