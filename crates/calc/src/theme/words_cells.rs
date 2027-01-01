//! The cells by which the lists of a theme alone give words a colour.
//!
//! On a theme of DiaCraft's own the words take a colour that reads on what they stand on (`readable.rs`), and no cell of the shape says which. The cells of a Quick Style can ask the lists for that
//! colour: another program, which goes by the lists alone, then shows the same.

use diacraft_doc::{CellAddr, FormulaSlot, RowKey, SheetRef};

use crate::eval::Evaluator;
use crate::eval::values::value::Rgb;
use crate::functions::color::to_hls;
use crate::theme::eval::{CONTRAST_GAP, Sel};
use crate::theme::font_colours::{LIGHT_ENTRY, LIGHT_NUMBER};
use crate::theme::names::P;

/// The entries of DiaCraft's own list for shapes that are the theme's dark colour, its light one and black, whatever colour the shape's font cell picks. They are asked before the others.
const OF_THE_THEME: [u32; 3] = [3, LIGHT_ENTRY, 5];

/// The entry of DiaCraft's own list for connectors that the cells name: each is the colour that `QuickStyleFontColor` picks.
const OF_A_CONNECTOR: u32 = 1;

/// The number of `QuickStyleFontColor` for the dark colour of the theme.
const DARK_NUMBER: u32 = 0;

/// The most entries that a number names: 100 and more name a style of the variant.
const MAX_ENTRIES: u32 = 99;

/// The bit of `QuickStyleVariation` that steps the colour of words, and nothing else, away from the background.
const STEPS_THE_WORDS: i64 = 2;

/// The cells by which the lists of the theme alone give the words of a shape a colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WordsCells {
    /// `QuickStyleFontMatrix`: the entry of the font list.
    pub entry: u32,
    /// `QuickStyleFontColor`, for an entry that is the colour this cell picks. `None` leaves the cell as it is.
    pub colour: Option<u32>,
    /// `QuickStyleVariation` without its bit for words, where that would step the colour. `None` leaves the cell as it is.
    pub variation: Option<i64>,
}

impl WordsCells {
    /// Each cell by its name, with its number.
    pub fn cells(self) -> impl Iterator<Item = (&'static str, i64)> {
        let colour = self.colour.map(|colour| ("QuickStyleFontColor", i64::from(colour)));
        let variation = self.variation.map(|variation| ("QuickStyleVariation", variation));
        [Some(("QuickStyleFontMatrix", i64::from(self.entry))), colour, variation].into_iter().flatten()
    }
}

impl<'d> Evaluator<'d, '_> {
    /// The cells by which the lists of the theme alone give the words of `sheet` the colour `shown`, and whether their entry has another style than the one that the sheet picks now. `None` where the
    /// lists cannot.
    pub(super) fn cells_that_give(&mut self, sheet: &SheetRef, shown: Rgb) -> Option<(WordsCells, bool)> {
        let cells = self.scheme_cells(sheet);
        let sel = self.select(sheet, cells).ok()?;
        let (entry, colour) = if sel.connector {
            let picks = [DARK_NUMBER, LIGHT_NUMBER];
            (OF_A_CONNECTOR, Some(picks.into_iter().find(|pick| self.colour_of_entry(&sel, OF_A_CONNECTOR, Some(*pick)) == Some(shown))?))
        } else {
            let last = u32::try_from(sel.lists.entries.fonts_for(false).len()).map_or(MAX_ENTRIES, |len| len.min(MAX_ENTRIES));
            let others = (1..=last).filter(|number| !OF_THE_THEME.contains(number));
            (OF_THE_THEME.into_iter().chain(others).find(|number| self.colour_of_entry(&sel, *number, None) == Some(shown))?, None)
        };
        let style = self.text_style(&sel, P::TextStyle).ok().and_then(|style| style.quantity().map(|style| style.stored));
        let restyles = style.unwrap_or(0.0) != self.style_of_entry(&sel, entry);
        Some((WordsCells { entry, colour, variation: self.variation_that_leaves(&sel, shown) }, restyles))
    }

    /// Whether the style of the letters of `sheet` is the theme's to say, in the first run.
    pub(super) fn style_is_the_themes(&self, sheet: &SheetRef) -> bool {
        let found = self.res.resolve(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"));
        found
            .and_then(|found| found.formula.cell)
            .is_some_and(|cell| matches!(&cell.formula, FormulaSlot::Local(formula) if formula.calls("THEMEVAL")))
    }

    /// `QuickStyleVariation` without its bit for words, where the sheet holds the bit and the colour `words` is so near to the background that the theme steps it to another.
    // Cuts QuickStyleVariation.
    #[expect(clippy::cast_possible_truncation, reason = "QuickStyleVariation is cut")]
    fn variation_that_leaves(&mut self, sel: &Sel<'d>, words: Rgb) -> Option<i64> {
        let variation = Some(self.theme_number(&sel.sheet, "QuickStyleVariation")).filter(|number| number.is_finite())?.trunc() as i64;
        if variation & STEPS_THE_WORDS == 0 {
            return None;
        }
        let light = |colour: Rgb| to_hls(colour).1;
        let is_near = self.background(sel).map_or(true, |behind| (light(words) - light(behind)).abs() < CONTRAST_GAP);
        is_near.then_some(variation & !STEPS_THE_WORDS)
    }
}
