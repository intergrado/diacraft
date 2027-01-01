//! The cells that say the colour of words as they are drawn to another program, which goes by the theme's lists alone: the words of a shape are drawn in the
//! colour that `calc` finds for its cell, and those that lie on other shapes in the one that reads there (`group_words.rs`).

use diacraft_calc::{Rgb, WordsCells, names_no_property};
use diacraft_doc::{CellAddr, FormulaSlot, Resolved, SheetRef};

use super::group_words;
use crate::cells::read::Cx;

/// The cells for the words of the sheet at `at` whose `Color` cell is `addr`: `None` where the lists give the colour that is drawn by themselves or cannot give it, and for words that do not ask the
/// theme for their colour.
pub(crate) fn of(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> Option<WordsCells> {
    let found = cx.res.resolve(at, addr)?;
    if !asks_for_the_colour_of_words(&found) {
        return None;
    }
    // The cell of a group answers for a fill that the group may not paint: what is drawn is the colour that reads on its members, or the cell's as it stands.
    let of_a_group = || group_words::is_a_group(cx, at).then(|| cx.colour_at(at, addr)).flatten();
    let on_others = group_words::colour(cx, at, addr).or_else(of_a_group);
    cx.words_cells(at, on_others.map(|colour| Rgb { r: colour.r, g: colour.g, b: colour.b }))
}

/// Whether the formula of a `Color` cell asks the theme for the colour of words, by the cell's own name or in words.
fn asks_for_the_colour_of_words(found: &Resolved<'_>) -> bool {
    let in_words = |formula: &FormulaSlot| match formula {
        FormulaSlot::Local(formula) => formula.calls("THEMEVAL") && formula.source.to_ascii_lowercase().contains("textcolor"),
        _ => false,
    };
    names_no_property(found) || found.formula.cell.is_some_and(|cell| in_words(&cell.formula))
}
