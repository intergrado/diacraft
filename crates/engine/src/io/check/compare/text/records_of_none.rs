//! The records that the style of a run or of a paragraph stated nothing of a group, against an `.odg` whose rows say nothing of the group either.
//!
//! **A VSDX file states each row past the first whole**, and a drawing from one holds such a record for every cell that the row was given (`diacraft_doc::restamp`). An `.odg` whose row has no such cell
//! has nothing to record it by. Where its row says something of the group, as a font, the record is asked for: without it the next file states that font.
//!
//! The rows are found by the letters that stand on them. (The stamp of a style knows the row that the markup gives, and DiaCraft's data may hold more of it.)

use std::borrow::Cow;
use std::collections::HashMap;

use diacraft_doc::restamp::paragraph_rows;
use diacraft_doc::whole_row::{Unsaid, whole_row_cells};
use diacraft_doc::{HeldStyleValue, OdfParagraph, OdfRun, Row, SectionKey, Sheet, Text, TextGroup, Value};

use super::super::super::cells::{is_default, kind_of};
use super::super::super::meter::Stop;
use super::super::stretches::{Paragraph, split};
use super::super::{Compare, text_bytes};
use super::states_none;

const LETTERS: &str = "Character";
const PARAGRAPHS: &str = "Paragraph";

/// The rows that a text of the file stands on. Those that no record asks for are left out.
#[derive(Default)]
pub(super) struct RowsUnder<'s> {
    /// The rows of letters and of paragraphs, by their numbers.
    letters: HashMap<u32, &'s Row>,
    paragraphs: HashMap<u32, &'s Row>,
    /// The paragraphs of the text with the rows of their letters, and the row of each.
    texts: Vec<Paragraph>,
    on_rows: Vec<u32>,
}

impl RowsUnder<'_> {
    /// Whether the row of the paragraph at `at` says something of `group`. So does one of a paragraph that is not there.
    fn paragraph_says(&self, at: usize, group: TextGroup) -> bool {
        let row = self.on_rows.get(at).map(|ix| self.paragraphs.get(ix));
        row.is_none_or(|row| row.is_some_and(|row| says_something_of(PARAGRAPHS, row, group)))
    }

    /// Whether a row of the letters that `run` lies over, in the paragraph at `at`, says something of `group`.
    fn letters_say(&self, at: usize, run: &OdfRun, group: TextGroup) -> bool {
        let Some(text) = self.texts.get(at) else { return true };
        let mut rows = text.rows_of_letters(run.from as usize, run.to as usize).filter_map(|ix| self.letters.get(&ix));
        rows.any(|row| says_something_of(LETTERS, row, group))
    }
}

impl Compare<'_, '_> {
    /// The rows of the file's text `after`, whose shape has `sheet`, that the records of `paragraphs` ask for. Charged before each walk.
    pub(super) fn rows_that_records_of_none_ask<'s>(
        &mut self,
        paragraphs: &[OdfParagraph],
        (after, sheet): (Option<&Text>, &'s Sheet),
    ) -> Result<RowsUnder<'s>, Stop> {
        let mut rows = RowsUnder::default();
        let Some(after) = after.filter(|_| self.reads_odg()) else { return Ok(rows) };
        if paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| run.style.held.iter().any(states_none)) {
            self.step((text_bytes(after) >> 6).saturating_add(after.parts.len()))?;
            rows.texts = split(after);
            rows.letters = self.rows_by_number(sheet, LETTERS)?;
        }
        if paragraphs.iter().any(|paragraph| paragraph.style.held.iter().any(is_record_of_a_paragraph)) {
            rows.on_rows = paragraph_rows(after, &mut |by| self.step(usize::try_from(by).unwrap_or(usize::MAX)))?;
            rows.paragraphs = self.rows_by_number(sheet, PARAGRAPHS)?;
        }
        Ok(rows)
    }

    fn rows_by_number<'s>(&mut self, sheet: &'s Sheet, section: &str) -> Result<HashMap<u32, &'s Row>, Stop> {
        let Some(section) = sheet.section(&SectionKey::new(section, None)) else { return Ok(HashMap::new()) };
        self.step(section.rows.len())?;
        Ok(section.rows.iter().filter(|row| !row.del).filter_map(|row| Some((row.ix?, &**row))).collect())
    }

    /// The held values `style` of a paragraph without each record of a group that the row of the file's paragraph `found`, the one at `at`, says nothing of.
    pub(super) fn without_records_of_a_silent_paragraph<'a>(
        &mut self,
        style: Cow<'a, [HeldStyleValue]>,
        (at, found): (usize, &OdfParagraph),
        rows: &RowsUnder<'_>,
    ) -> Result<Cow<'a, [HeldStyleValue]>, Stop> {
        if !self.reads_odg() || !style.iter().any(is_record_of_a_paragraph) {
            return Ok(style);
        }
        self.step(style.len().saturating_mul(found.style.held.len().max(1)))?;
        let is_silent = |group: TextGroup| !found.style.held.iter().any(|value| value.group == group) && !rows.paragraph_says(at, group);
        Ok(Cow::Owned(style.iter().filter(|value| !(is_record_of_a_paragraph(value) && is_silent(value.group))).cloned().collect()))
    }

    /// `runs` without each record of a group that the rows of their letters in the file, in the paragraph at `at` whose runs are `found`, say nothing of.
    pub(super) fn without_records_of_silent_runs<'a>(
        &mut self,
        mut runs: Cow<'a, [OdfRun]>,
        (at, found): (usize, &[OdfRun]),
        rows: &RowsUnder<'_>,
    ) -> Result<Cow<'a, [OdfRun]>, Stop> {
        if !self.reads_odg() || !runs.iter().any(|run| run.style.held.iter().any(states_none)) {
            return Ok(runs);
        }
        // (The letters under a run are looked for once for each of its records, of which there is one for a group at the most.)
        let looked = rows.texts.get(at).map_or(0, Paragraph::stretches).saturating_mul(TextGroup::ALL.len());
        self.step(runs.len().saturating_mul(found.len().saturating_add(looked).max(1)))?;
        for run in runs.to_mut() {
            let over: Vec<&OdfRun> = found.iter().filter(|other| other.from < run.to && run.from < other.to).collect();
            let records = |group: TextGroup| over.iter().any(|other| other.style.held.iter().any(|value| value.group == group));
            let silent: Vec<TextGroup> = run.style.held.iter().filter(|value| states_none(value)).map(|value| value.group).collect();
            let silent: Vec<TextGroup> =
                silent.into_iter().filter(|group| !over.is_empty() && !records(*group) && !rows.letters_say(at, run, *group)).collect();
            run.style.held.retain(|value| !(states_none(value) && silent.contains(&value.group)));
        }
        Ok(runs)
    }
}

fn is_record_of_a_paragraph(value: &HeldStyleValue) -> bool {
    states_none(value) && value.group.is_paragraph()
}

/// Whether a cell of `row`, of the section `section`, says of `group` what a row without it does not: any value but the one that a missing cell reads as.
fn says_something_of(section: &str, row: &Row, group: TextGroup) -> bool {
    // The underline is a bit of `Style`, which the other bits say nothing of.
    let is_underlined = |bits: f64| (bits / 4.0).floor() % 2.0 != 0.0;
    let unsaid = Unsaid::under_a_root(false, "");
    group.cells().iter().filter_map(|name| Some((*name, row.cells.get(*name)?))).any(|(name, cell)| {
        let Some(value) = cell.value.as_ref() else { return true };
        if group == TextGroup::Underline && name == "Style" {
            return Value::number(value).is_none_or(is_underlined);
        }
        let read_as = whole_row_cells(section, &unsaid).find(|(of, _)| *of == name).map(|(_, value)| value);
        !is_default(kind_of(Some(section), name, cell), value.text()) && read_as != Some(value.text())
    })
}
