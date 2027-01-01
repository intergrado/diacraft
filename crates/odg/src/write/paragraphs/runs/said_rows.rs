//! The rows of a text by which a save compares and writes its words: the cells that a style of a run or of a paragraph can say.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellName, FormulaSlot, Reading, Row, Section, Shape, Sheet, Stamp, Text, TextGroup, TextPart, Value, stamp_text_group, stamp_text_row,
};

use super::paragraph_views::has_unsaid_parts;
use super::unsaid::lost_by_the_list;
use super::{has_no_attribute, row_parts, worked_out};
use crate::lang::Letters;

/// The place after a bullet.
const GAP: &str = "TextPosAfterBullet";

/// The word for the theme's value, which a file may hold in any case.
const THEMED: &str = "Themed";

/// The cells that no style says of the rows of a text, each by whether it is of a paragraph's row, its name and the text of its value.
type Unsaid<'s> = HashSet<(bool, &'s str, Option<&'s str>)>;

/// The sheets of a text as the file has it and as a save writes it, with the cells that a style says ([`said_by_styles`]).
pub(crate) type SaidSheets<'s> = (Cow<'s, Sheet>, Cow<'s, Sheet>);

/// The key of a paragraph row for the cells its gap and its indents say: their written values and units, absent where no cell stands with a value.
type RowKey = [Option<(Value, Option<Arc<str>>)>; 3];

/// **`old` and `new`, the sheets of a text as the file has it and as a save writes it, without the cells of their text rows whose attribute cannot hold the value**: a size below 0, a face by its place
/// in a table that no file has, the word for the theme's value. DiaCraft's data carries the rows of such a text whole ([`rides_anew`]). A cell that has no attribute stays: [`super::Rows::of_values`]
/// leaves it out of the style, and tells its row from another by it. Each cell of the rows is a step, and is judged once.
pub(crate) fn said_by_styles<'s>(old: &'s Sheet, new: &'s Sheet, palette: &dyn Fn(i64) -> Option<String>, steps: &mut u64) -> SaidSheets<'s> {
    let mut unwritable = |sheet: &'s Sheet| {
        cells_of(sheet, steps, |name, cell, paragraph| !has_no_attribute(name, cell, paragraph) && !is_said(name, cell, paragraph, palette))
    };
    let (of_the_file, of_the_save) = (unwritable(old), unwritable(new));
    (without(old, &of_the_file, steps), without(new, &of_the_save, steps))
}

/// **Whether the text of `new` holds what no markup says where the file's, that of `old`, does not**: a tab stop marker or an element of another format, or a cell of its rows. An undo brings such a text
/// back after a save of an edit that took it away. The data of the file does not carry it, so this save puts it there. The value that a theme gives a cell is nothing new where the file has the word for it.
pub(crate) fn rides_anew(old: &Shape, new: &Shape, palette: &dyn Fn(i64) -> Option<String>, steps: &mut u64) -> bool {
    if has_unsaid_parts(new.text.as_ref()) && !has_unsaid_parts(old.text.as_ref()) || bullet_lost_anew(&old.sheet, &new.sheet, steps) {
        return true;
    }
    let unsaid = |name: &str, cell: &Cell, paragraph: bool| !is_said(name, cell, paragraph, palette);
    let of_the_save = cells_of(&new.sheet, steps, unsaid);
    if of_the_save.is_empty() {
        return false;
    }
    let of_the_file = cells_of(&old.sheet, steps, unsaid);
    of_the_save.iter().any(|cell| !of_the_file.contains(cell) && !of_the_file.contains(&(cell.0, cell.1, Some(THEMED))))
}

/// Whether a paragraph's row of `new` holds what its list style does not give back ([`lost_by_the_list`]) and no row of `old`, the file's, has the same cells: the file's data does not carry it yet, and a
/// change of its mark or face may copy the list it stood in by widths. Each cell of the paragraphs' rows is a step.
fn bullet_lost_anew(old: &Sheet, new: &Sheet, steps: &mut u64) -> bool {
    let mut lost = |sheet: &Sheet| -> HashSet<String> {
        let mut out = HashSet::new();
        for row in sheet.sections.iter().filter(|section| is_of_paragraphs(section)).flat_map(|section| section.rows.iter()) {
            *steps = steps.saturating_add(row.cells.len() as u64);
            if lost_by_the_list(row) {
                let cells = row.cells.iter().map(|(name, cell)| format!("{}={};", name.as_str(), cell.value.as_ref().map_or("", Value::text)));
                out.insert(cells.collect());
            }
        }
        out
    };
    let of_the_save = lost(new);
    !of_the_save.is_empty() && !of_the_save.is_subset(&lost(old))
}

/// **Whether another program shows the words of `shape` otherwise than DiaCraft does**, for a format that no style says: a share of the color that is none from 0 to 1, the bold or the italic of a style that is out of the
/// range of its attributes, a size of its own for complex scripts, a place after a bullet, a cell whose formula has no value, and tab stops that a marker names. What DiaCraft does not draw either is not among them:
/// a language that is none, a transparency of 0. The word for the theme's value is not either, for the caller writes what it shows.
pub(crate) fn shown_otherwise(shape: &Shape, palette: &dyn Fn(i64) -> Option<String>, steps: &mut u64) -> bool {
    shown_otherwise_in_lists(shape, false, palette, steps)
}

/// The key of a paragraph row for its gap and its two indents.
fn row_key(row: &Row) -> RowKey {
    [GAP, "IndLeft", "IndFirst"].map(|name| row.cells.get(name).and_then(|cell| cell.value.clone().map(|value| (value, cell.unit.clone()))))
}

/// The keys of the paragraph rows that a text holds: the rows whose stamp is one the file's paragraphs hold, or whose indent stamps are the ones their held indent values name. Each row's cells are a step.
fn held_row_keys(text: &Text, sections: &[Arc<Section>], steps: &mut u64) -> HashSet<RowKey> {
    let held: HashSet<Stamp> =
        text.ext.get().map_or_else(HashSet::new, |data| data.odf.paragraphs.iter().filter_map(|para| para.style.stamp).collect());
    let mut held_left: HashSet<Stamp> = HashSet::new();
    let mut held_first: HashSet<Stamp> = HashSet::new();
    if let Some(data) = text.ext.get() {
        for value in data.odf.paragraphs.iter().flat_map(|para| para.style.held.iter()) {
            match value.group {
                TextGroup::IndLeft => held_left.extend(value.stamp),
                TextGroup::IndFirst => held_first.extend(value.stamp),
                _ => {}
            }
        }
    }
    let mut keys = HashSet::new();
    if held.is_empty() {
        return keys;
    }
    for section in sections.iter().filter(|section| is_of_paragraphs(section)) {
        for row in &section.rows {
            *steps = steps.saturating_add(row.cells.len() as u64);
            if row.ix.is_some()
                && (held.contains(&stamp_text_row(row))
                    || ((!held_left.is_empty() || !held_first.is_empty())
                        && (held_left.is_empty() || held_left.contains(&stamp_text_group(row, TextGroup::IndLeft)))
                        && (held_first.is_empty() || held_first.contains(&stamp_text_group(row, TextGroup::IndFirst)))))
            {
                keys.insert(row_key(row));
            }
        }
    }
    keys
}

/// [`shown_otherwise`] for a text of which `in_lists` tells whether each line with a bullet stands in a list of the file, whose style says the place after the bullet.
pub(crate) fn shown_otherwise_in_lists(shape: &Shape, in_lists: bool, palette: &dyn Fn(i64) -> Option<String>, steps: &mut u64) -> bool {
    let Some(text) = shape.text.as_ref() else { return false };
    let sections = &shape.sheet.sections;
    *steps = steps.saturating_add(sections.len() as u64);
    let held_rows = held_row_keys(text, sections, steps);
    // The rows with such a cell: of a paragraph or of a run, the number, and whether it is drawn beside complex letters alone.
    let mut drawn: Vec<(bool, u32, bool)> = Vec::new();
    for section in sections.iter().filter(|section| is_of_the_text(section)) {
        let paragraph = is_of_paragraphs(section);
        for row in &section.rows {
            let Some(ix) = row.ix else { continue };
            *steps = steps.saturating_add(row.cells.len() as u64);
            let row_holds = if paragraph && !held_rows.is_empty() {
                *steps = steps.saturating_add(row.cells.len() as u64).saturating_add(1);
                held_rows.contains(&row_key(row))
            } else {
                false
            };
            let by_list = |name: &str| (in_lists || row_holds) && paragraph && name == GAP;
            let unsaid = row.cells.iter().filter(|(name, cell)| !by_list(name.as_str()) && !is_said(name.as_str(), cell, paragraph, palette));
            // (One that is drawn beside any letters stands before one that is not.)
            drawn.extend(unsaid.filter_map(|(name, cell)| drawn_by(name.as_str(), cell, row)).min().map(|complex| (paragraph, ix, complex)));
        }
    }
    let tabs = sections.iter().any(|section| section.name.as_str() == "Tabs");
    // The words are read for such a row or a tab stop alone: a long text of plain rows costs nothing here.
    if drawn.is_empty() && !tabs {
        return false;
    }
    *steps = steps.saturating_add(text.parts.len() as u64);
    let (mut run, mut of_a_paragraph, mut used) = (0, 0, BTreeSet::new());
    let (mut letters, mut tab, mut stops) = (Letters::default(), false, false);
    for part in &text.parts {
        match part {
            TextPart::Cp(ix) => run = *ix,
            TextPart::Pp(ix) => of_a_paragraph = *ix,
            TextPart::Tp(ix) => stops |= *ix != 0,
            TextPart::Chars(shown) | TextPart::Fld { text: shown, .. } => {
                *steps = steps.saturating_add(shown.len() as u64 / 64);
                used.extend([(false, run), (true, of_a_paragraph)]);
                tab |= shown.contains('\t');
                letters.add(shown);
            }
            _ => {}
        }
    }
    let complex_letters = letters.has_complex();
    (tabs && tab && stops) || drawn.iter().any(|(paragraph, ix, complex)| used.contains(&(*paragraph, *ix)) && (!complex || complex_letters))
}

/// Whether DiaCraft draws by the cell `name` of `row`, one that no style says: `None` where it does not, and else whether it does so beside letters of a complex script alone.
fn drawn_by(name: &str, cell: &Cell, row: &Row) -> Option<bool> {
    let number = |cell: &Cell| cell.value.as_ref().and_then(Value::number).filter(|number| number.is_finite());
    let drawn = match (name, number(cell)) {
        ("ColorTrans", Some(share)) => share != 0.0,
        ("Style", Some(bits)) => bits.rem_euclid(64.0) >= 1.0,
        ("ComplexScriptSize", Some(size)) => return (size > 0.0).then_some(true),
        (GAP, Some(place)) => place != 0.0 && row.cells.get("Bullet").and_then(number).is_some_and(|kind| kind != 0.0),
        _ => cell.value.is_none() && matches!(cell.formula, FormulaSlot::Local(_)),
    };
    drawn.then_some(false)
}

/// Every cell of the text rows of `sheet` that `is_one`, asked with its name and whether its row is a paragraph's.
fn cells_of<'s>(sheet: &'s Sheet, steps: &mut u64, is_one: impl Fn(&str, &Cell, bool) -> bool) -> Unsaid<'s> {
    let mut unsaid = Unsaid::new();
    for section in sheet.sections.iter().filter(|section| is_of_the_text(section)) {
        let paragraph = is_of_paragraphs(section);
        for row in section.rows.iter() {
            *steps = steps.saturating_add(row.cells.len() as u64);
            unsaid.extend(
                row.cells.iter().filter(|(name, cell)| is_one(name.as_str(), cell, paragraph)).map(|(name, cell)| key(paragraph, name, cell)),
            );
        }
    }
    unsaid
}

/// `sheet` without the cells `unsaid` of its text rows; the sheet itself where there is none.
fn without<'s>(sheet: &'s Sheet, unsaid: &Unsaid<'_>, steps: &mut u64) -> Cow<'s, Sheet> {
    if unsaid.is_empty() {
        return Cow::Borrowed(sheet);
    }
    let mut said = sheet.clone();
    for section in said.sections.iter_mut().filter(|section| is_of_the_text(section)) {
        let paragraph = is_of_paragraphs(section);
        let rows = &mut Arc::make_mut(section).rows;
        for at in 0..rows.len() {
            let Some(row) = rows.get_mut(at) else { continue };
            *steps = steps.saturating_add(row.cells.len() as u64);
            if row.cells.iter().any(|(name, cell)| unsaid.contains(&key(paragraph, name, cell))) {
                Arc::make_mut(row).cells.retain(|name, cell| !unsaid.contains(&key(paragraph, name, cell)));
            }
        }
    }
    Cow::Owned(said)
}

fn is_of_the_text(section: &Section) -> bool {
    section.name.as_str() == "Character" || is_of_paragraphs(section)
}

fn is_of_paragraphs(section: &Section) -> bool {
    section.name.as_str() == "Paragraph"
}

fn key<'c>(paragraph: bool, name: &'c CellName, cell: &'c Cell) -> (bool, &'c str, Option<&'c str>) {
    let text = |value: &'c Value| if value.reading() == Reading::Themed { THEMED } else { value.text() };
    (paragraph, name.as_str(), cell.value.as_ref().map(text))
}

/// Whether a style says the cell `name` of a row of the runs, or of the paragraphs.
fn is_said(name: &str, cell: &Cell, paragraph: bool, palette: &dyn Fn(i64) -> Option<String>) -> bool {
    if cell.value.as_ref().is_some_and(|value| value.reading() == Reading::Themed) {
        return false;
    }
    let Ok(value) = worked_out(cell) else { return false };
    if paragraph {
        row_parts::paragraph_parts(&[(name, value)]).is_ok()
    } else {
        row_parts::run_cell(name, &value, palette, None, &mut String::new()).is_ok()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/said_rows/tests.rs"]
mod tests;
