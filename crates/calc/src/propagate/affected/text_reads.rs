//! What `TEXTWIDTH` and `TEXTHEIGHT` read of the sheet that holds the text, and its text does not name.
//!
//! Each of them reads every cell of three sections and eight more cells of that sheet, always the same ones. So a cell that measures is listed once for the sheet, under one place
//! ([`words_place`]), and a change of any of those cells looks it up there ([`shapes_the_words`]).

use std::collections::HashSet;

use diacraft_doc::{CellName, RowKey, SectionKey, text_wrap};

use crate::eval::{Env, Evaluator};
use crate::facts::{Facts, TextRead};
use crate::rules::READING_BYTES;

use super::{Found, Key, KeyCell, Reader, direct_place, part_sheet};

/// The name that what shapes the words of a sheet is read under together. No cell has it.
const WORDS_GROUP: &str = "\u{0}words";

/// The sections read whole: the formats of the runs and the tab stops.
const SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// The cells read directly under the sheet. The row that keeps the words whole ([`text_wrap`]) is read besides.
const CELLS: [&str; 7] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin", "VerticalAlign", "TextDirection", "DefaultTabStop"];

/// The scale of the page or master that the sheet is on, which is read there.
const SCALE: [&str; 2] = ["PageScale", "DrawingScale"];

/// The place that the cells which measure the words of a sheet are listed under.
pub(super) fn words_place() -> KeyCell {
    direct_place(WORDS_GROUP)
}

/// Whether the cell in this place shapes the words of its sheet, so that a change of it reaches what is listed under [`words_place`].
pub(super) fn shapes_the_words((section, row, cell): &KeyCell) -> bool {
    match section {
        None => row.is_none() && CELLS.contains(&cell.as_str()),
        Some(key) if key.ix.is_none() && SECTIONS.contains(&key.name.as_str()) => true,
        Some(key) => keeps_words_whole(key, row.as_ref(), cell),
    }
}

/// Whether the cell is the one that keeps the words of a text whole, its row in any letter case.
fn keeps_words_whole(section: &SectionKey, row: Option<&RowKey>, cell: &CellName) -> bool {
    let kept = text_wrap::cell();
    kept.section.as_ref() == Some(section)
        && kept.cell == *cell
        && matches!(row, Some(RowKey::Name(name)) if name.eq_ignore_ascii_case(text_wrap::ROW))
}

/// Lists `reader`, the `ord`-th formula of its sheet, whose `facts` say that it measures text, under what shapes the words of each sheet whose text it reads, and under the scale of the page or
/// master that sheet is on: once each, however often the formula names the text. `false` when the budget ran out.
pub(super) fn list_measure(ev: &mut Evaluator<'_, '_>, found: &mut Found, facts: &Facts, env: &Env, reader: &Reader, ord: u64) -> bool {
    let mut listed: HashSet<Key> = HashSet::new();
    for read in &facts.text_reads {
        let holder = match read {
            TextRead::Own => Some(reader.0.clone()),
            TextRead::Of(r) => ev.locate(r, env).ok().map(|(sheet, _)| sheet),
        };
        let Some(holder) = holder else { continue };
        let scale = part_sheet(&holder).into_iter().flat_map(|part| SCALE.map(|name| (part.clone(), direct_place(name))));
        for key in std::iter::once((holder.clone(), words_place())).chain(scale) {
            if listed.contains(&key) {
                continue;
            }
            if !ev.steps(1) || !found.charge(ev, READING_BYTES) {
                return false;
            }
            listed.insert(key.clone());
            found.cross.push((key, reader.clone(), ord));
        }
    }
    true
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/affected/text_reads/tests.rs"]
mod tests;
