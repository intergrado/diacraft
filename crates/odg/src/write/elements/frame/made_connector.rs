//! A `draw:line` of the file that a save makes a `draw:connector` of (the connector rows): the element keeps its place, its attributes and all it holds.

use super::Editor;
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::markup::scan::ScanShape;

impl Editor<'_, '_> {
    /// Makes a `draw:connector` of the type `line` of the `draw:line` at `shape`, in its place: LibreOffice draws that type as the straight line between its ends. `ends` are the two ends on the page
    /// (inches, y up), for a line whose ends no other edit writes: each is then said as the connector's own, with no `draw:transform`. `free` tells which ends (the begin, the end) are glued to nothing.
    ///
    /// **What a line has no meaning for and a connector has goes** (a `draw:line-skew`, the shape that a free end names): a file that is not valid may hold them, and the reader would take them for the
    /// connector's own.
    pub(crate) fn make_connector(&mut self, shape: &ScanShape, ends: Option<[(f64, f64); 2]>, free: [bool; 2]) -> Result<(), WriteError> {
        self.rename(shape, "connector");
        let mut tag = self.tag(shape)?;
        self.charge()?;
        match tag.find(&mut self.scopes, Ns::Draw, "type", self.work) {
            Some(at) => tag.set(&mut self.splicer, at, "line")?,
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "type", "line")?,
        }
        if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "line-skew", self.work) {
            self.charge()?;
            tag.remove(&mut self.splicer, at)?;
        }
        for (is_free, start) in free.into_iter().zip([true, false]) {
            if is_free {
                self.unglue(shape, start)?;
            }
        }
        match ends {
            Some(ends) => self.set_ends(shape, ends),
            None => Ok(()),
        }
    }

    /// Whether this save made a connector of the element at `shape`: the only element that it renames to one.
    pub(crate) fn is_made_connector(&self, shape: &ScanShape) -> bool {
        self.renamed.get(&shape.open.0).is_some_and(|name| name.rsplit(':').next() == Some("connector"))
    }
}
