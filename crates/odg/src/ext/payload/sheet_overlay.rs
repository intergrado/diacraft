//! Puts what DiaCraft's data carries of a sheet over the sheet that the reader rebuilt.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellName, Cells, Section, Sheet};

use crate::error::OdgError;
use crate::ext::names::Gone;
use crate::ext::section_twins::put_over;

/// Puts cells, sections and removals over a sheet: the removals first, then the cells, then the sections (those of a key replace the sections of the key, or are put
/// last: [`put_over`]). `Err` for more sections than a sheet may hold.
///
/// The work is linear in the sections of the sheet and of what is put over it: the sections that are gone are taken out in one pass over a set of their keys, and
/// the sections put are found by an index of the keys that follows the list as it grows, so that none is searched for among the others. **A walk of the sheet's
/// sections is what the caller charges** (`docfile::charge_overlay`: one item for each section of each pass), so each is made cheap: the keys are hashed, and a
/// section's name is a shared one that a key holds by a count and does not copy (the index of owned strings cost several times what a
/// pass over a list of sections does).
pub(crate) fn overlay(sheet: &mut Sheet, cells: Cells, sections: Vec<Arc<Section>>, gone: &[Gone]) -> Result<(), OdgError> {
    crate::ext::native::gradient::drop_the_markup_s_switch(sheet, &cells, &sections, gone);
    let mut gone_sections: HashSet<(&str, Option<u32>)> = HashSet::new();
    for g in gone {
        match g {
            Gone::Cell(name) => {
                sheet.cells.remove(&CellName::new(name));
            }
            Gone::Section(key) => {
                gone_sections.insert((key.name.as_str(), key.ix));
            }
            Gone::Name | Gone::NameU | Gone::Text => {}
        }
    }
    if !gone_sections.is_empty() {
        sheet.sections.retain(|s| !gone_sections.contains(&(s.name.as_str(), s.ix)));
    }
    for (name, cell) in cells {
        sheet.cells.insert(name, cell);
    }
    put_over(&mut sheet.sections, sections);
    if sheet.sections.len() > diacraft_doc::MAX_SECTIONS_PER_SHEET {
        return Err(OdgError::TooComplex { what: "sections in one sheet", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 });
    }
    Ok(())
}
