//! What a save gave a file, in a comparison: a drawing that was opened from the file holds it, and the drawing that was saved does not. That is no change that anybody made.

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Shape, SheetRef};

use super::calls::{colour_of, colours_on};
use super::{holds_a_theme_of_ours, needed, with_told};
use crate::across::paired::{Paired, unlike};

/// The cells that say the colour of words by the theme's lists.
const NUMBERS: [&str; 3] = ["QuickStyleFontMatrix", "QuickStyleFontColor", "QuickStyleVariation"];

/// `doc` with the cells of `other` for the colour of words, on each shape whose own a save would give it in their place. `None` when there is no such shape.
pub(crate) fn without_those_given(doc: &Document, other: &Document) -> Option<Document> {
    if !holds_a_theme_of_ours(doc) {
        return None;
    }
    let found = unlike(doc, other, &|here, there| words_of(here) != words_of(there));
    if found.is_empty() {
        return None;
    }
    let mut bare = doc.clone();
    found.iter().for_each(|one| set_as_there(&mut bare, one));
    let (given, _) = with_told(&bare, &needed(&bare, None))?;
    let is_given = |one: &&Paired<'_>| given.shape(&one.at).is_some_and(|shape| words_of(shape) == words_of(one.here));
    let mut out: Option<Document> = None;
    for one in found.iter().filter(is_given) {
        set_as_there(out.get_or_insert_with(|| doc.clone()), one);
    }
    out
}

/// The cells of a shape that a save may give it: the numbers, and the colour of each run that it holds itself.
fn words_of(shape: &Shape) -> (Vec<Option<&Cell>>, Vec<(u32, &Cell)>) {
    (NUMBERS.iter().map(|name| shape.sheet.cell(name)).collect(), colours_on(shape).collect())
}

/// Gives the shape in `doc` the cells that it has in the other drawing: the numbers, and the colours of the runs that both hold by the same formula or that it holds there alone, as inherited.
fn set_as_there(doc: &mut Document, one: &Paired<'_>) {
    let Some(mut sheet) = doc.counted_mut(&SheetRef::Shape(one.at.clone())) else { return };
    for name in NUMBERS {
        let addr = CellAddr::direct(name);
        match one.there.sheet.cell(name) {
            Some(cell) => {
                // Refused only for a sheet with as many cells as one may hold: the comparison then tells the number.
                let _ = sheet.set_cell(&addr, cell.clone());
            }
            None => {
                sheet.remove_cell(&addr);
            }
        }
    }
    for (run, cell) in colours_on(one.there) {
        let here = colours_on(one.here).find(|(ix, _)| *ix == run).map(|(_, cell)| &cell.formula);
        if here.map_or(cell.formula == FormulaSlot::Inherit, |here| *here == cell.formula) {
            // Refused only for a sheet with no room for it: the comparison then tells the colour.
            let _ = sheet.set_cell(&colour_of(run), cell.clone());
        }
    }
}
