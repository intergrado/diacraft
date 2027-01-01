//! The glue of the connectors of the file that the model changed.

use std::collections::BTreeMap;

use super::super::{Editor, Targets, WriteError, refuse};
use crate::write::changes::compare::{GlueEdit, GlueTo, PageDiff};
use crate::write::markup::scan::ScanPage;
use crate::write::splice::shapes::route::Route;

impl Editor<'_, '_> {
    /// Writes the glue of the connectors of the file that the model changed: each end glued to a shape now names it, and the point of it, as a new connector's end does.
    /// The route of such a connector was written before its ends had their names, and gets its skew here. **An end glued to a connector is written free**: the markup names nothing, and the end keeps the place its cells give it.
    pub(super) fn write_glued_now(
        &mut self,
        (scan, diff): (&ScanPage, &PageDiff),
        glued_now: &[(GlueEdit, GlueTo)],
        (names, glue_of, is_free): Targets<'_>,
    ) -> Result<(), WriteError> {
        let mut named: BTreeMap<u32, [Option<Option<u32>>; 2]> = BTreeMap::new();
        for (edit, to) in glued_now {
            let shape = scan.shape(edit.ord).ok_or(WriteError::Mismatch("a connector the model glued is not in the part"))?;
            let name = names(to.target).ok_or(WriteError::Unsupported("a connector glued to a shape the writer cannot name"))?;
            let point = match to.part {
                3 => None,
                part if part >= 100 => Some(
                    glue_of(to.target, part - 100)
                        .ok_or(WriteError::Unsupported("a connector glued to a connection point past the ones a shape can hold"))?,
                ),
                _ => return refuse("a connection of a kind the writer does not know"),
            };
            let [start, end] = named.entry(edit.ord).or_default();
            if is_free(to.target, to.part) {
                self.unglue(shape, edit.start)?;
                *if edit.start { start } else { end } = Some(None);
                continue;
            }
            self.write_glue_end(shape, edit.start, &name, point)?;
            *if edit.start { start } else { end } = Some(point);
        }
        let waits = std::mem::take(&mut self.skew_waits);
        if waits.is_empty() {
            return Ok(());
        }
        self.work.charge_steps(diff.shapes.len())?;
        for change in diff.shapes.iter().filter(|change| waits.contains(&change.ord)) {
            let Some(Route::Path(segs)) = &change.route else { continue };
            let points = named.get(&change.ord).copied().unwrap_or_default();
            let shape = scan.shape(change.ord).ok_or(WriteError::Mismatch("a connector the model glued is not in the part"))?;
            self.set_line_skew(shape, segs, (diff.page_at, change.id), (diff.height, points))?;
        }
        Ok(())
    }
}
