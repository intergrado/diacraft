//! The rows and sections a shape of a master no longer has, and taking them off an instance that holds nothing of its own in them.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{FormulaSlot, Row, RowKey, Section, SectionKey, Shape, Sheet};

use crate::draw::Problem;

/// The rows and sections that a shape of the master held before an Update and does not hold after it. A section gone takes its rows with it.
#[derive(Debug, Default)]
pub(super) struct Gone {
    rows: HashSet<(SectionKey, RowKey)>,
    sections: HashSet<SectionKey>,
}

impl Gone {
    /// What `now`, the shape of the master as the Update leaves it, no longer has of `was`.
    pub(super) fn between(was: &Sheet, now: &Sheet) -> Gone {
        let mut after: HashMap<SectionKey, &Section> = HashMap::new();
        for section in now.sections.iter().filter(|section| !section.del) {
            after.entry(key_of(section)).or_insert(section);
        }
        let mut gone = Gone::default();
        for section in was.sections.iter().filter(|section| !section.del) {
            let key = key_of(section);
            let Some(current) = after.get(&key) else {
                gone.sections.insert(key);
                continue;
            };
            for row in section.rows.iter().filter(|row| !row.del) {
                let Some(row_key) = row.key(section.name.as_str()) else { continue };
                if current.row(&row_key).is_none_or(|row| row.del) {
                    gone.rows.insert((key.clone(), row_key));
                }
            }
        }
        gone
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.sections.is_empty()
    }

    /// How many rows and sections are gone.
    pub(super) fn len(&self) -> usize {
        self.rows.len().saturating_add(self.sections.len())
    }

    /// Whether [`Gone::take_off`] would take anything off a shape with the sheet `sheet`.
    pub(super) fn holds(&self, sheet: &Sheet) -> bool {
        sheet.sections.iter().any(|section| {
            let key = key_of(section);
            section.rows.iter().any(|row| self.takes_row(&key, section, row)) || self.takes_section(&key, section)
        })
    }

    /// Takes off `shape` the rows that are gone and that it holds nothing of its own in, and then each gone section that holds nothing of its own.
    pub(super) fn take_off(&self, shape: &mut Shape) -> Result<(), Problem> {
        let mut counted = shape.counted_sheet();
        let cut: Vec<SectionKey> = counted
            .sheet
            .sections
            .iter()
            .filter(|section| section.rows.iter().any(|row| self.takes_row(&key_of(section), section, row)))
            .map(|section| key_of(section))
            .collect();
        for key in cut {
            let section = counted.section_mut(&key).map_err(|why| Problem::failed(format!("An instance cannot be changed: {why}")))?;
            let name = section.name.clone();
            section.retain_rows(|row| !(self.row_is_gone(&key, name.as_str(), row) && holds_nothing_own(row)));
        }
        counted.remove_sections(|section| self.takes_section(&key_of(section), section));
        Ok(())
    }

    fn row_is_gone(&self, key: &SectionKey, section: &str, row: &Row) -> bool {
        self.sections.contains(key) || row.key(section).is_some_and(|row_key| self.rows.contains(&(key.clone(), row_key)))
    }

    fn takes_row(&self, key: &SectionKey, section: &Section, row: &Row) -> bool {
        self.row_is_gone(key, section.name.as_str(), row) && holds_nothing_own(row)
    }

    /// Whether the section itself goes: it is gone from the master and the shape holds nothing of its own in it.
    fn takes_section(&self, key: &SectionKey, section: &Section) -> bool {
        self.sections.contains(key) && !holds_own(section)
    }
}

pub(super) fn key_of(section: &Section) -> SectionKey {
    SectionKey::new(section.name.as_str(), section.ix)
}

/// Whether a shape holds anything of its own in the section: a deletion, or a cell that is not the master's (`Inh`).
pub(super) fn holds_own(section: &Section) -> bool {
    section.del || section.cells.values().any(|cell| cell.formula != FormulaSlot::Inherit) || section.rows.iter().any(|row| !holds_nothing_own(row))
}

fn holds_nothing_own(row: &Row) -> bool {
    !row.del && row.cells.values().all(|cell| cell.formula == FormulaSlot::Inherit)
}
