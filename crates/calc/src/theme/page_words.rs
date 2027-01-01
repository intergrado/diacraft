//! The colours that words may take which lie on other shapes, those of a group before all, on a page with a theme of DiaCraft's. A theme gives most groups no colour of words, so their words keep
//! the root style's where it reads, or the theme's answer where the group follows it or asks for it, and else take the first of the theme's dark colour, its light one, white and black that does.
//!
//! What lies under the words is the reader's to find: the renderer knows what a member paints and where. A group's word may lie on several colours, and one colour of words then reads on a part of
//! it only: what counts is the contrast at the middle of the places, from which at least half of them read as well.

use diacraft_color::Rgba;
use diacraft_doc::SheetRef;

use crate::eval::Evaluator;
use crate::eval::values::value::{Rgb, Value};
use crate::functions::color::theme_selected;
use crate::theme::names::P;
use crate::theme::readable::{BLACK, PAPER, READABLE, has_ours, ours};

/// The colours that words may take on a page with a theme of DiaCraft's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageWords {
    /// The theme's dark colour (`dk1`).
    dark: Option<Rgb>,
    /// The colour that the theme's lists give words on a dark fill.
    light: Option<Rgb>,
}

impl PageWords {
    /// The colour of words over `grounds`, the colours seen at places along them: `own` where it reads at the middle of the places, else the first of the theme's dark colour, its light one, white
    /// and black that does, and the one with the highest contrast there where none does. `own` for words over no place.
    pub fn on(self, own: Rgb, grounds: &[Rgb]) -> Rgb {
        let mut best = (own, f64::NEG_INFINITY);
        for words in [Some(own), self.dark, self.light, Some(PAPER), Some(BLACK)].into_iter().flatten() {
            let Some(contrast) = at_the_middle(words, grounds) else { return own };
            if contrast >= READABLE {
                return words;
            }
            if contrast > best.1 {
                best = (words, contrast);
            }
        }
        best.0
    }
}

impl Evaluator<'_, '_> {
    /// The colours that a group's words may take on the page `page`; `None` where the page selects no theme of DiaCraft's. A group holds no scheme cells that say so, and the page answers for it.
    pub fn page_words(&mut self, page: &SheetRef) -> Option<PageWords> {
        if !has_ours(self.doc) {
            return None;
        }
        let cells = self.scheme_cells(page);
        // A scheme of 0 for the lists is no list.
        if !theme_selected(cells) || cells[2] == 0.0 {
            return None;
        }
        let sel = self.select(page, cells).ok().filter(ours)?;
        let dark = match self.property(&sel, P::Slot(0)) {
            Ok(Value::Color(dark)) => Some(dark),
            _ => None,
        };
        let light = self.light_words(&sel);
        (!self.exhausted()).then_some(PageWords { dark, light })
    }
}

/// The contrast ratio of `words` at the middle of the places `grounds`, taken in the order of their contrast; `None` for no place.
fn at_the_middle(words: Rgb, grounds: &[Rgb]) -> Option<f64> {
    let opaque = |colour: Rgb| Rgba::rgb(colour.r, colour.g, colour.b);
    // Most of the 256 places of a word lie on one colour, so the ratio is worked out where the colour changes from one place to the next.
    let mut last: Option<(Rgb, f64)> = None;
    let mut ratio_on = |ground: Rgb| match last {
        Some((same, ratio)) if same == ground => ratio,
        _ => last.insert((ground, opaque(words).contrast(opaque(ground)))).1,
    };
    let mut ratios: Vec<f64> = grounds.iter().map(|ground| ratio_on(*ground)).collect();
    ratios.sort_by(f64::total_cmp);
    ratios.get(ratios.len() / 2).copied()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/calc/src/theme/page_words/tests.rs"]
mod tests;
