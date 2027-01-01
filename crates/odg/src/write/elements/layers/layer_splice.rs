//! The writes into a part's bytes for the layers that were renamed or removed: the elements of a layer set and the `draw:layer` of the elements of a page.

use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml_scan::{TagKind, scan_tags};

use super::SetEdit;
use crate::read::values::names::Ns;
use crate::write::markup::scan::{LayerTag, ScanPage};
use crate::write::splice::attrs::TagEdit;
use crate::write::{PageDiff, WriteError};

/// What a save holds for the layer names it writes, in the words of its limit.
const NAMES_HELD: &str = "memory for the layer names a save wrote";

impl crate::write::elements::frame::Editor<'_, '_> {
    /// Writes the edits of a layer set on the `draw:layer` elements `tags` (those of the set that the reader makes rows of, in order): a renamed one has its `draw:name`
    /// written in place, and a removed one goes with the white space before it. Gives the elements left, under their names after the save.
    pub(crate) fn edit_layer_set(&mut self, tags: &[LayerTag], edits: &[SetEdit]) -> Result<Vec<LayerTag>, WriteError> {
        if !SetEdit::any(edits) {
            return Ok(tags.to_vec());
        }
        let removed: HashSet<usize> = tags.iter().zip(edits).filter(|(_, edit)| **edit == SetEdit::Remove).map(|(tag, _)| tag.open.0).collect();
        let ends = self.element_ends(tags, &removed)?;
        let mut left = Vec::new();
        for (at, tag) in tags.iter().enumerate() {
            self.work.charge_steps(1)?;
            match edits.get(at) {
                Some(SetEdit::Remove) => {
                    let end = ends.get(&tag.open.0).copied().ok_or(WriteError::Mismatch("a layer of the set that has no end"))?;
                    self.splicer.remove(lead_of(self.bytes, tag.open.0), end);
                }
                Some(SetEdit::Rename(new)) => {
                    let bytes = self.bytes;
                    let edit = TagEdit::untracked(bytes, tag.open, tag.scope, self.work)?;
                    let name = edit
                        .find(&mut self.scopes, Ns::Draw, "name", self.work)
                        .ok_or(WriteError::Mismatch("a layer of the set that has no name"))?;
                    self.work.charge_attribute(self.limits)?;
                    self.work.hold(edit.written_len(name, new), NAMES_HELD)?;
                    edit.set(&mut self.splicer, name, new)?;
                    left.push(LayerTag { name: new.clone(), ..tag.clone() });
                }
                _ => left.push(tag.clone()),
            }
        }
        Ok(left)
    }

    /// Writes the `draw:layer` of the elements of `page` that name a layer the save renamed or removed, or whose first layer has another name now. A shape the save gives the
    /// layer it declares and a figure the save writes again are left to those writes.
    pub(crate) fn write_layer_moves(&mut self, page: &ScanPage, diff: &PageDiff) -> Result<(), WriteError> {
        let writes = &diff.layers.writes;
        if writes.moves.is_empty() {
            return Ok(());
        }
        let written: HashSet<u32> = diff
            .shapes
            .iter()
            .filter(|shape| shape.layer.is_some())
            .map(|shape| shape.ord)
            .chain(diff.faces.iter().filter_map(|face| face.file))
            .collect();
        for step in &writes.moves {
            self.work.charge_steps(1)?;
            if written.contains(&step.ord) {
                continue;
            }
            let shape = page.shape(step.ord).ok_or(WriteError::Mismatch("a shape that the part does not hold"))?;
            let bytes = self.bytes;
            let tag = TagEdit::untracked(bytes, shape.open, shape.scope, self.work)?;
            let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "layer", self.work) else { continue };
            let held = tag.read_text(at);
            if step.writes_over(&held, &writes.gone) {
                self.work.hold(tag.written_len(at, &step.now), NAMES_HELD)?;
                self.set_layer(shape, &step.now)?;
            }
        }
        Ok(())
    }

    /// Where each element whose start tag begins at one of `starts` ends. A tag that closes itself says it; the others are found by one scan of the
    /// part, charged to the bytes a save may scan.
    fn element_ends(&mut self, tags: &[LayerTag], starts: &HashSet<usize>) -> Result<HashMap<usize, usize>, WriteError> {
        let bytes = self.bytes;
        let empty = |tag: &&LayerTag| bytes.get(..tag.open.1).is_some_and(|head| head.ends_with(b"/>"));
        let mut ends: HashMap<usize, usize> = tags.iter().filter(|tag| starts.contains(&tag.open.0)).filter(empty).map(|tag| tag.open).collect();
        if ends.len() == starts.len() {
            return Ok(ends);
        }
        self.work.charge_scan(bytes.len(), self.limits)?;
        let mut container = Work::default();
        let mut open: Option<(usize, usize)> = None;
        let result = scan_tags(bytes, &self.limits.container.xml, &mut container, |tag| -> Result<(), ()> {
            match (tag.kind, open) {
                (TagKind::Empty, _) if starts.contains(&tag.start) => {
                    ends.insert(tag.start, tag.end);
                }
                (TagKind::Open, None) if starts.contains(&tag.start) => open = Some((tag.start, tag.depth)),
                (TagKind::Close, Some((start, depth))) if tag.depth == depth => {
                    ends.insert(start, tag.end);
                    open = None;
                }
                _ => {}
            }
            Ok(())
        });
        self.work.package.scan_events = self.work.package.scan_events.saturating_add(container.xml_events);
        result.map_err(|_| WriteError::Mismatch("a part that cannot be scanned again for its layers"))?;
        Ok(ends)
    }
}

/// Where the unit of the element that starts at `start` starts: the white space directly before it when that is all that stands between it and a tag, else its own start.
fn lead_of(bytes: &[u8], start: usize) -> usize {
    let mut at = start;
    while at.checked_sub(1).and_then(|before| bytes.get(before)).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')) {
        at -= 1;
    }
    if at.checked_sub(1).and_then(|before| bytes.get(before)) == Some(&b'>') { at } else { start }
}
