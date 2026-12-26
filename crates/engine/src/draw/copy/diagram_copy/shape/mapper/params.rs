//! The settings that a library shape of draw.io's keeps beside its name (M-KEEP and), given back to the cell that is written by that
//! name.

use diacraft_doc::{Shape, SheetRef};
use diacraft_mxfile::library::{PARAMS_ROW, params_of};
use diacraft_mxfile::write::Cell;

use super::{Mapper, user_text};

impl Mapper<'_, '_> {
    /// Puts the settings that the shape keeps on its `cell`, whose style is whole, when that style says the shape's draw.io name: each that passes the check of the open and is no key of the
    /// style. A shape that is written by its outline, or as a group, loses them and is counted once.
    pub(super) fn keep_params(&mut self, sheet: &SheetRef, shape: &Shape, cell: &mut Cell) {
        let Some(kept) = user_text(self.reader, sheet, PARAMS_ROW) else { return };
        let Some(name) = user_text(self.reader, sheet, "drawio_shape") else { return };
        let params = params_of(&name, &kept);
        if params.is_empty() {
            return;
        }
        if !cell.style.iter().any(|(key, value)| *key == "shape" && *value == name) {
            self.count("drawio_write_params_dropped", shape);
            return;
        }
        let said = |key: &str| cell.style.iter().any(|(own, _)| *own == key);
        cell.settings = params.iter().filter(|(key, _)| !said(key)).map(|(key, value)| (key.to_owned(), value.to_owned())).collect();
    }
}
