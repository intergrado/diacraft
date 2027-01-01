//! The sections a shape has once its master's are merged in, each cell with the formula and the value it resolves to.

use super::{Flattener, MAX_ROWS, MAX_SECTIONS};
use crate::io::formats::odgfile::flatten::Work;
use diacraft_doc::{CellAddr, CellName, Row, RowKey, Section, SectionKey, Sheet, SheetRef};
use std::sync::Arc;

/// The cells directly under a section that a copy is given.
const FLAGS: [&str; 5] = ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];

impl Flattener<'_, '_, '_> {
    /// The sections called `name` that the shape has once its master's are merged in, each with the cells and rows it resolves to, put into `sheet`.
    pub(super) fn sections(&self, at: &SheetRef, name: &str, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for key in self.section_keys(at, name)? {
            work.tick(1)?;
            let section = self.merged_section(at, &key, work)?;
            sheet.sections.push(Arc::new(section));
        }
        Ok(())
    }

    /// The sections called `name` that the shape has once its master's are merged in, by their keys.
    pub(super) fn section_keys(&self, at: &SheetRef, name: &str) -> Result<Vec<SectionKey>, String> {
        match self.look.res.effective_sections_within(at, name, MAX_SECTIONS) {
            None => Ok(Vec::new()),
            Some(Ok(keys)) => Ok(keys),
            Some(Err(count)) => Err(format!("a new shape has {count} {name} sections, and an .odg save writes at most {MAX_SECTIONS}")),
        }
    }

    /// The section `key` of the shape merged with its master's, cell by cell.
    pub(super) fn merged_section(&self, at: &SheetRef, key: &SectionKey, work: &mut Work) -> Result<Section, String> {
        let res = &self.look.res;
        let name = key.name.as_str();
        let mut section = Section::new(name, key.ix);
        for flag in FLAGS {
            work.tick(1)?;
            let addr = CellAddr { section: Some(key.clone()), row: None, cell: CellName::new(flag) };
            if let Some(found) = res.resolve(at, &addr).filter(|r| r.value.cell.is_some() || r.formula.cell.is_some()) {
                section.cells.insert(CellName::new(flag), self.rebuilt(at, &addr, &found, work)?);
            }
        }
        // The rows are counted before any is merged, held to what the budget has left: the merge of a section is paid for as it is asked, and a section
        // too long for the budget is the budget's refusal, and one too long for a shape is the shape's.
        let left = usize::try_from(work.cap.saturating_sub(work.steps)).unwrap_or(usize::MAX).min(MAX_ROWS);
        let rows = match res.effective_rows_within(at, key, left) {
            None => Vec::new(),
            Some(Ok(rows)) => rows,
            Some(Err(count)) => {
                work.tick(u64::try_from(count).unwrap_or(u64::MAX))?;
                return Err(format!("a new shape has a {name} section of {count} rows, and an .odg save writes at most {MAX_ROWS}"));
            }
        };
        work.tick(u64::try_from(rows.len()).unwrap_or(u64::MAX))?;
        for effective in rows {
            work.tick(u64::try_from(effective.cells.len()).unwrap_or(u64::MAX))?;
            let mut row = Row { row_type: effective.row_type.clone(), ..Row::default() };
            match &effective.key {
                RowKey::Ix(ix) => row.ix = Some(*ix),
                RowKey::Name(n) => row.name = Some(Arc::clone(n)),
            }
            for (cell_name, found) in &effective.cells {
                let addr = CellAddr { section: Some(key.clone()), row: Some(effective.key.clone()), cell: cell_name.clone() };
                row.cells.insert(cell_name.clone(), self.rebuilt(at, &addr, found, work)?);
            }
            section.rows.push(Arc::new(row));
        }
        Ok(section)
    }
}
