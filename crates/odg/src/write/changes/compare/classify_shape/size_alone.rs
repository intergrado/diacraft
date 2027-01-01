//! The size of a line end that is not there.

use diacraft_doc::Sheet;

use super::restated::ENDS;
use crate::write::elements::own::Tier2Delta;
use crate::write::styling::stylemap::StyleEdit;

/// **A size beside no line end is in DiaCraft's data**: the width of a marker says how big an end is, and a style with no marker says nothing of it. So it is where an edit takes the end away, or changes the size of an end that is not
/// there. A line that gets an end again has it in the size it had. `sheet` is the shape's after the edit.
pub(super) fn carry(edit: &StyleEdit, sheet: &Sheet, delta: &mut Option<Tier2Delta>) {
    for (arrow, size) in ENDS {
        let is_written = edit.changes.iter().any(|(name, _)| *name == arrow || *name == size);
        let is_there = edit.line.iter().any(|(name, number)| *name == arrow && *number != 0.0);
        if let Some((name, cell)) = sheet.cells.get_key_value(size).filter(|_| is_written && !is_there) {
            let cells = &mut delta.get_or_insert_default().cells;
            if !cells.contains_key(name) {
                cells.insert(name.clone(), cell.clone());
            }
        }
    }
}
