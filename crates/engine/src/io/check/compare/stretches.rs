//! A text told paragraph by paragraph: its characters, and the stretches of them that each `Character`, `Paragraph` and `Tabs` row formats.
//!
//! A text's markers (`cp`, `pp`, `tp`) name a row for the characters after them. The rows are compared as cells of the sheet, so what is asked here is which characters each
//! formats: the rows of one place give a character one format, whatever their numbers.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Row, RowKey, Section, SectionKey, Sheet, SheetRef, Text, TextPart, ValueKind, cell_info, listed_cells, root_text,
};

use super::super::BY_CHARACTERS;
use super::super::cells::{Same, is_default, kind_of, own_formula, same_formula};
use super::super::class::Class;
use super::super::meter::Stop;
use super::whole_rows::{Side, names_rows};
use super::{Compare, RESOLVE_STEPS, effective, text_bytes};

/// The sections whose rows the markers name, in the order of the rows of a [`Stretch`].
const MARKED: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// A paragraph: its characters and the stretches they make.
#[derive(Default)]
pub(super) struct Paragraph {
    pub(super) characters: String,
    stretches: Vec<Stretch>,
}

/// Characters that follow one another under the same three rows: how many, and the `IX` of the row of each section of [`MARKED`].
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stretch {
    count: usize,
    rows: [u32; 3],
}

/// What a comparison of the rows of a shape's text works with: its sheets, and what each pair of rows was found to be.
struct Rows<'a> {
    sheets: &'a (SheetRef, SheetRef),
    local: (&'a Sheet, &'a Sheet),
    same: HashMap<(usize, u32, u32), bool>,
}

impl Paragraph {
    /// Whether each character of the paragraph has the rows, by their numbers, that it has in `other`, a paragraph of the same characters.
    pub(super) fn stands_on_the_rows_of(&self, other: &Paragraph) -> bool {
        self.stretches == other.stretches
    }

    /// How many stretches the characters make.
    pub(super) fn stretches(&self) -> usize {
        self.stretches.len()
    }

    /// The number of the `Character` row of each stretch with a character from `from` up to `to`.
    pub(super) fn rows_of_letters(&self, from: usize, to: usize) -> impl Iterator<Item = u32> + '_ {
        let mut end = 0usize;
        self.stretches.iter().filter_map(move |stretch| {
            let start = end;
            end = end.saturating_add(stretch.count);
            (start < to && from < end).then(|| stretch.rows.first().copied()).flatten()
        })
    }

    /// Adds characters formatted by `rows`.
    fn add(&mut self, characters: &str, rows: [u32; 3]) {
        if characters.is_empty() {
            return;
        }
        self.characters.push_str(characters);
        let count = characters.chars().count();
        match self.stretches.last_mut() {
            Some(last) if last.rows == rows => last.count = last.count.saturating_add(count),
            _ => self.stretches.push(Stretch { count, rows }),
        }
    }
}

impl Compare<'_, '_> {
    /// The class a shape differs in because characters of its text are formatted otherwise in the file: a paragraph whose characters came back and whose rows give one of them
    /// another format. → as bits. A paragraph whose characters differ is told as text.
    pub(super) fn rows_of_characters(
        &mut self,
        sheets: &(SheetRef, SheetRef),
        local: (&Sheet, &Sheet),
        before: Option<&Text>,
        after: Option<&Text>,
    ) -> Result<u32, Stop> {
        let (Some(before), Some(after)) = (before, after) else { return Ok(0) };
        // Where neither text names a row but the first of its section, the same rows format every character of both.
        if self.muted & BY_CHARACTERS == 0 && !names_rows(before) && !names_rows(after) {
            return Ok(0);
        }
        let bytes = text_bytes(before).saturating_add(text_bytes(after));
        self.step(before.parts.len().saturating_add(after.parts.len()).saturating_add(bytes >> 6))?;
        let mut rows = Rows { sheets, local, same: HashMap::new() };
        for (at, (wanted, found)) in split(before).iter().zip(split(after).iter()).enumerate() {
            if wanted.characters == found.characters && !self.same_stretches(&mut rows, &wanted.stretches, &found.stretches)? {
                return Ok(self.flag(Class::TextFormatting, || format!("characters of the paragraph {at} are formatted by other rows")));
            }
        }
        Ok(0)
    }

    /// Whether two lists of stretches over the same characters give each of them one format. The rows of a paragraph and of its tabs are those at its start.
    fn same_stretches(&mut self, rows: &mut Rows<'_>, wanted: &[Stretch], found: &[Stretch]) -> Result<bool, Stop> {
        self.step(wanted.len().saturating_add(found.len()))?;
        let (mut wanted, mut found) = (wanted.iter().copied(), found.iter().copied());
        let (mut here, mut there) = (wanted.next(), found.next());
        let mut sections = MARKED.len();
        while let (Some(a), Some(b)) = (here, there) {
            for (section, (&x, &y)) in a.rows.iter().zip(&b.rows).enumerate().take(sections) {
                // (Where the sheet's comparison leaves text rows out, all of them ([`BY_CHARACTERS`]) or, in a splice, those the file numbers anew ([`Compare::is_renumbered`]), rows of one number are
                // compared here too.)
                let by_letters = self.muted & BY_CHARACTERS != 0 || self.splice.is_some();
                if (x != y || by_letters) && !self.same_row_format(rows, section, x, y)? {
                    return Ok(false);
                }
            }
            sections = 1;
            let count = a.count.min(b.count);
            here = if a.count > count { Some(Stretch { count: a.count - count, ..a }) } else { wanted.next() };
            there = if b.count > count { Some(Stretch { count: b.count - count, ..b }) } else { found.next() };
        }
        Ok(true)
    }

    /// Whether the first row of the file's section, `after`, **with what the shape's styles give it**, gives all that the row `wanted` of the drawing holds. The reader gives letters of one look one
    /// row, and leaves out of its first row what the styles give (the size): the plain letters after a word made bold, which the drawing holds in a whole row of their own, have the first row in the
    /// file. (That the letters have a row of their look is asked apart, [`Compare::rows_of_characters`].)
    pub(super) fn first_row_gives(&self, sheets: &(SheetRef, SheetRef), section: &str, wanted: &Row, after: &Section) -> bool {
        let first = RowKey::Ix(0);
        if after.row(&first).is_none_or(|row| row.del) {
            return false;
        }
        if !self.meter.charge(wanted.cells.len().saturating_mul(RESOLVE_STEPS)) {
            return true;
        }
        wanted.cells.iter().filter(|(name, _)| !name.as_str().starts_with("ODF")).all(|(name, cell)| {
            let Some(value) = cell.value.as_ref().filter(|_| own_formula(cell).is_none()) else { return false };
            let given = effective(self.resolver_after(), &sheets.1, &CellAddr::in_row(section, None, first.clone(), name.as_str())).value;
            let kind = kind_of(Some(section), name.as_str(), cell);
            match given {
                Some(found) => self.same(kind, value.text(), found).is_ok_and(|same| same != Same::No),
                None => {
                    is_left_to_the_text(name.as_str(), cell)
                        || self.is_unsaid_in_the_file(section, wanted.ix.unwrap_or(0), (name.as_str(), cell), value.text())
                }
            }
        })
    }

    /// Whether the row `wanted` of the drawing and the row `found` of the file, of one section, give one format: every cell the section lists or either row holds, as the shape
    /// has it through its masters and style sheets. Worked out once for each pair of rows of a text.
    fn same_row_format(&mut self, rows: &mut Rows<'_>, section: usize, wanted: u32, found: u32) -> Result<bool, Stop> {
        if let Some(&same) = rows.same.get(&(section, wanted, found)) {
            return Ok(same);
        }
        let name = MARKED.get(section).copied().unwrap_or_default();
        let key = SectionKey::new(name, None);
        let row_of = |sheet: &Sheet, ix: u32| sheet.section(&key).and_then(|section| section.row(&RowKey::Ix(ix))).map(Arc::clone);
        let (one, other) = (row_of(rows.local.0, wanted), row_of(rows.local.1, found));
        self.step(one.as_ref().map_or(1, |row| row.cells.len().max(1)))?;
        // Rows of one number that hold the same cells: the sheets above them are compared apart.
        if wanted == found && self.muted & BY_CHARACTERS == 0 && one.as_ref().map(|row| &row.cells) == other.as_ref().map(|row| &row.cells) {
            rows.same.insert((section, wanted, found), true);
            return Ok(true);
        }
        let held = |row: &Option<Arc<Row>>| -> Vec<String> {
            row.as_ref().map(|row| row.cells.keys().map(|cell| cell.as_str().to_owned()).collect()).unwrap_or_default()
        };
        let listed = listed_cells().filter(|(of, _, _)| *of == Some(name)).map(|(_, cell, _)| cell.to_owned());
        let mut cells: Vec<String> = listed.chain(held(&one)).chain(held(&other)).collect();
        cells.sort_unstable();
        cells.dedup();
        let mut same = true;
        for cell in &cells {
            self.step(RESOLVE_STEPS.saturating_mul(2))?;
            let info = cell_info(Some(name), cell);
            let kind = if info.listed { info.kind } else { ValueKind::Scalar };
            let given = effective(self.resolver_before(), &rows.sheets.0, &CellAddr::in_row(name, None, RowKey::Ix(wanted), cell)).value;
            let has = effective(self.resolver_after(), &rows.sheets.1, &CellAddr::in_row(name, None, RowKey::Ix(found), cell)).value;
            same = match (given, has) {
                (_, Some(has)) if name == "Character" && cell == "LangID" && self.is_language_of_the_letters(&rows.sheets.0, wanted, has) => true,
                (Some(given), Some(has)) => self.same(kind, given, has)? != Same::No,
                (Some(one), None) => {
                    self.is_nothing_said(name, cell, kind, one)? || self.is_stated_to_be_whole(Side::File, (name, wanted), (cell, kind), one)?
                }
                (None, Some(one)) => {
                    self.is_nothing_said(name, cell, kind, one)? || self.is_stated_to_be_whole(Side::Drawing, (name, found), (cell, kind), one)?
                }
                (None, None) => true,
            };
            // (The rows of a VSDX file are compared here in place of the cells of one number, which would tell a formula that is gone.)
            same = same && (self.reads_odg() || keeps_the_formula(one.as_deref(), other.as_deref(), cell));
            if !same {
                break;
            }
        }
        rows.same.insert((section, wanted, found), same);
        Ok(same)
    }

    /// Whether `one`, which one side gives the cell `cell` of a row of the section `name`, says no more than the other, which gives the cell nothing.
    fn is_nothing_said(&self, name: &str, cell: &str, kind: ValueKind, one: &str) -> Result<bool, Stop> {
        Ok(is_default(kind, one) || (self.reads_odg() && leaves_to_the_text(cell, one)) || self.is_drawn_unstated(name, cell, kind, one)?)
    }

    /// Whether `one` is what is drawn for the cell `cell` of a row of the section `name` that nothing gives (`diacraft_doc::root_text`), in an `.odg` and where the rows are told by their characters
    /// ([`BY_CHARACTERS`]): a row read from the markup states its size and its scale, which a row of the drawing may leave unsaid. **A row of `IX` 1 or more takes nothing from a style sheet**, so letters
    /// that the drawing has on row 0, and the file on a row of their own, show the scale 100% by the sheet in the one and by nothing in the other.
    fn is_drawn_unstated(&self, name: &str, cell: &str, kind: ValueKind, one: &str) -> Result<bool, Stop> {
        if self.muted & BY_CHARACTERS == 0 && !self.reads_odg() {
            return Ok(false);
        }
        let drawn = root_text::CELLS.iter().find(|drawn| drawn.section == Some(name) && drawn.name == cell);
        Ok(match drawn {
            Some(drawn) => self.same(kind, drawn.value, one)? != Same::No,
            None => false,
        })
    }
}

/// The paragraphs of a text: the characters and the shown text of its fields, split at every line break (a carriage return is a paragraph break), the empty paragraphs at the
/// end left off.
pub(super) fn split(text: &Text) -> Vec<Paragraph> {
    let mut list: Vec<Paragraph> = vec![Paragraph::default()];
    let mut rows = [0_u32; 3];
    // A carriage return and a line feed after it are one break.
    let mut after_return = false;
    for part in &text.parts {
        let chars: &str = match part {
            TextPart::Chars(chars) => chars,
            TextPart::Fld { text, .. } => text,
            TextPart::Cp(ix) => {
                rows[0] = *ix;
                continue;
            }
            TextPart::Pp(ix) => {
                rows[1] = *ix;
                continue;
            }
            TextPart::Tp(ix) => {
                rows[2] = *ix;
                continue;
            }
            TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) | TextPart::Hidden(_) => continue,
        };
        // The text is copied once, in slices between the breaks (the breaks are ASCII, so a slice ends where a character does).
        let mut start = 0;
        for (at, byte) in chars.bytes().enumerate() {
            if byte != b'\r' && byte != b'\n' {
                continue;
            }
            if let (Some(last), Some(slice)) = (list.last_mut(), chars.get(start..at)) {
                last.add(slice, rows);
            }
            // (A slice that is empty after a return that a line feed follows is no break of its own.)
            let continues_return = byte == b'\n' && after_return && start == at;
            if !continues_return {
                list.push(Paragraph::default());
            }
            after_return = byte == b'\r';
            start = at.saturating_add(1);
        }
        if let (Some(last), Some(slice)) = (list.last_mut(), chars.get(start..)) {
            if !slice.is_empty() {
                after_return = false;
            }
            last.add(slice, rows);
        }
    }
    while list.last().is_some_and(|paragraph| paragraph.characters.is_empty()) {
        list.pop();
    }
    list
}

/// Whether the cell is a size that is left to the text (-1), which a file says nothing of.
pub(super) fn is_left_to_the_text(name: &str, cell: &Cell) -> bool {
    cell.value.as_ref().is_some_and(|value| leaves_to_the_text(name, value.text()))
}

/// Whether `text`, the value of the cell `name`, leaves a size to the text.
fn leaves_to_the_text(name: &str, text: &str) -> bool {
    matches!(name, "ComplexScriptSize" | "BulletFontSize") && text.trim() == "-1"
}

/// Whether the row `found` of the file has the formula of its own that the row `wanted` of the drawing has in the cell `cell`, if it has one.
fn keeps_the_formula(wanted: Option<&Row>, found: Option<&Row>, cell: &str) -> bool {
    let formula_of = |row: Option<&'_ Row>| row.and_then(|row| row.cells.get(cell)).and_then(own_formula).map(str::to_owned);
    formula_of(wanted).is_none_or(|own| formula_of(found).is_some_and(|there| same_formula(&own, &there) != Same::No))
}
