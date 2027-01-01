//! Rows numbered by first use of each distinct set of what a run's (or a paragraph's) chain resolves.

use super::TextRules;
use crate::read::{Reader, cost};

use crate::read::values::cells::{SHORT_TEXT, text};

use crate::read::styling::props::{self};

use crate::read::styling::sheets;

use crate::error::OdgError;

use diacraft_doc::Cell;

use std::collections::HashMap;

/// Rows numbered by first use of each distinct set of what a run's (or a paragraph's) chain resolves.
#[derive(Default)]
pub(super) struct Numbering {
    by_key: HashMap<String, u32>,
    pub(super) rows: Vec<Vec<(&'static str, Cell)>>,
}

impl Numbering {
    /// The row of a run (or a paragraph) whose chain resolves `full`, given `base`, what the shape's own chain resolves. Row 0 holds every cell
    /// `full` has that `base` does not give (the cells of the run's styles and of their parents,
    /// wherever they differ from what the shape's links give) and leaves the rest to the shape's links; a row of `IX` 1 or more holds
    /// every cell, since in the model it inherits by `IX` through a style row that does not exist.
    pub(super) fn row(&mut self, r: &mut Reader, base: &[(&'static str, Cell)], full: Vec<(&'static str, Cell)>) -> Result<u32, OdgError> {
        let key = key_of(r, &full);
        if let Some(ix) = self.by_key.get(&key) {
            return Ok(*ix);
        }
        let cells = if self.rows.is_empty() { differing(r, full, base) } else { full };
        r.take_cells(cells.len())?;
        // A row with no cells is put on no sheet: the entry for it here goes with the text.
        if !cells.is_empty() {
            r.take_items(cost::ROW)?;
        }
        r.take_bytes(key.len())?;
        let ix = u32::try_from(self.rows.len()).unwrap_or(u32::MAX);
        self.by_key.insert(key, ix);
        self.rows.push(cells);
        Ok(ix)
    }

    /// The row of a run ([`Numbering::row`]). A row from 1 holds the fallback colour itself because it inherits nothing in the model. Row 0 takes the shape's.
    pub(super) fn run_row(
        &mut self,
        r: &mut Reader,
        base: &[(&'static str, Cell)],
        full: Vec<(&'static str, Cell)>,
        rules: TextRules,
    ) -> Result<u32, OdgError> {
        let before = self.rows.len();
        let ix = self.row(r, base, full)?;
        if before > 0
            && let Some(made) = self.rows.get_mut(before)
            && !made.iter().any(|(name, _)| *name == "Color")
        {
            r.take_cells(1)?;
            if made.is_empty() {
                r.take_items(cost::ROW)?;
            }
            // A formatting stamp records the colour a style states, so its implicit black takes no entry.
            let fixed_unstated_letters = r.report.fixed_unstated_letters && rules == TextRules::Current;
            let colour = if fixed_unstated_letters { text("#000000") } else { Cell::automatic_colour() };
            made.push(("Color", colour));
        }
        Ok(ix)
    }

    /// The row of a paragraph ([`Numbering::row`]). **A row from 1 whose chain says no alignment, or no line height, says the one the root is given for it**: it inherits
    /// nothing in the model, which would centre it at 1.2 lines. Row 0 takes the shape's.
    pub(super) fn paragraph_row(&mut self, r: &mut Reader, base: &[(&'static str, Cell)], full: Vec<(&'static str, Cell)>) -> Result<u32, OdgError> {
        let before = self.rows.len();
        let ix = self.row(r, base, full)?;
        if before > 0
            && let Some(made) = self.rows.get_mut(before)
        {
            let had_none = made.is_empty();
            r.take_cells(sheets::unstated_defaults(made))?;
            if had_none && !made.is_empty() {
                r.take_items(cost::ROW)?;
            }
        }
        Ok(ix)
    }
}

/// A set of cells as a key, for numbering distinct sets.
///
/// A long value is named by where it is held, not copied: such values are a style's texts, one shared value for each (`StyleTexts::value`),
/// so a run that shows a family of a million characters makes a key of a few bytes, and two runs of one style make the same key. The
/// address names the text only while the text is alive and in its place, which a shared value is for the whole read (the reader holds it);
/// a debug build asserts that every long text a key names is one (`Reader::assert_shared_long`: a
/// type that only `StyleTexts` can make would change the cell type of every conversion in `props.rs`, `sheets.rs` and here, so the
/// assertion stands at the one place the address is used, which every cell of every text row passes through).
#[cfg_attr(not(debug_assertions), expect(unused_variables, reason = "the reader is read only by the debug assertion on shared long texts"))]
fn key_of(r: &Reader, cells: &[(&'static str, Cell)]) -> String {
    let value = |c: &Cell| match c.value.as_ref().map(diacraft_doc::Value::text) {
        Some(text) if text.len() > SHORT_TEXT => {
            #[cfg(debug_assertions)]
            r.assert_shared_long(text);
            format!("@{:x}:{}", text.as_ptr() as usize, text.len())
        }
        Some(text) => text.to_owned(),
        None => String::new(),
    };
    let mut parts: Vec<String> = cells
        .iter()
        .map(|(n, c)| format!("{n}={}|{}|{}{}", value(c), c.formula.text().unwrap_or(""), c.unit.as_deref().unwrap_or(""), c.sign()))
        .collect();
    parts.sort();
    parts.join(";")
}

/// The cells of `full` that `base` does not give: those whose name `base` lacks, or whose value, formula or unit differ.
fn differing(r: &mut Reader, full: Vec<(&'static str, Cell)>, base: &[(&'static str, Cell)]) -> Vec<(&'static str, Cell)> {
    r.cells_scanned(full.len().saturating_mul(base.len()));
    let mut out = Vec::new();
    for (name, cell) in full {
        let same = base.iter().find(|(n, _)| *n == name).is_some_and(|(_, b)| props::same_cell(r, &cell, b) && cell.unit == b.unit);
        if !same {
            out.push((name, cell));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/text/numbering/tests.rs"]
mod tests;
