//! The formulas that the masters give to the frames of their shapes, for the count of the save note: a member of a group that takes its place or its size from the group holds no formula itself, and its
//! master's names the group.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Master, Shape};

use super::{Count, Own};

/// The cells of the frame of a shape that is no line: a shape of an `.odg` takes the formulas of these from its master without holding them.
const FRAME: [&str; 9] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY"];

/// What the masters of a drawing give to the frames of their shapes, each master read once, when the first shape asks.
pub(super) struct MasterFrames<'a> {
    doc: &'a Document,
    /// The masters by their `ID`; `None` before the first shape asks.
    by_id: Option<HashMap<u32, &'a Master>>,
    read: HashMap<u32, Frames>,
}

/// The shapes of one master.
#[derive(Default)]
struct Frames {
    /// The `ID` of the one shape that an instance stands for; `None` where the master has none or several.
    top: Option<u32>,
    /// By the `ID` of a shape, the cells of [`FRAME`] whose formula reads another shape: a bit each, in that order. A shape with no such cell is not here.
    reading: HashMap<u32, u16>,
}

impl<'a> MasterFrames<'a> {
    pub(super) fn of(doc: &'a Document) -> MasterFrames<'a> {
        MasterFrames { doc, by_id: None, read: HashMap::new() }
    }

    /// Whether `shape` takes a formula for a cell of its frame that reads another shape. `master` is the one it is of: its own, or that of the nearest shape round it that has one. `None` when the
    /// count stopped.
    pub(super) fn is_read_by(&mut self, count: &mut Count, shape: &Shape, master: Option<u32>) -> Option<bool> {
        let inherits = |name: &str| shape.sheet.cell(name).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Inherit));
        let Some(id) = master.filter(|_| FRAME.iter().any(|name| inherits(name))) else { return Some(false) };
        if !self.read.contains_key(&id) {
            let frames = self.frames(count, id)?;
            self.read.insert(id, frames);
        }
        let Some(frames) = self.read.get(&id) else { return Some(false) };
        // An instance stands for the one shape of its master, whatever `MasterShape` says beside `Master`.
        let of = if shape.master.is_some() { frames.top } else { shape.master_shape };
        let reading = of.and_then(|of| frames.reading.get(&of)).copied().unwrap_or(0);
        Some(FRAME.iter().enumerate().any(|(at, name)| reading & (1 << at) != 0 && inherits(name)))
    }

    /// The shapes of the master `id` whose frame reads another shape. A master, a shape and a cell is a step, as in the count of a page. `None` when the count stopped.
    fn frames(&mut self, count: &mut Count, id: u32) -> Option<Frames> {
        if self.by_id.is_none() {
            if !count.take(u64::try_from(self.doc.masters.len()).unwrap_or(u64::MAX)) {
                return None;
            }
            let mut by_id = HashMap::new();
            for master in &self.doc.masters {
                by_id.entry(master.id).or_insert(&**master);
            }
            self.by_id = Some(by_id);
        }
        let Some(master) = self.by_id.as_ref().and_then(|masters| masters.get(&id)) else { return Some(Frames::default()) };
        let mut live = master.shapes.iter().filter(|shape| !shape.del);
        let top = live.next().filter(|_| live.next().is_none()).map(|shape| shape.id);
        let mut frames = Frames { top, reading: HashMap::new() };
        let mut stack: Vec<&Arc<Shape>> = master.shapes.iter().collect();
        while let Some(shape) = stack.pop() {
            if !count.take(1) {
                return None;
            }
            let mut reading = 0;
            for (at, name) in FRAME.iter().enumerate() {
                let mut cross = false;
                if !count.cells(shape.sheet.cell(name).into_iter(), Own { id: shape.id, name: shape.name_u.as_deref() }, &mut cross) {
                    return None;
                }
                reading |= u16::from(cross) << at;
            }
            if reading != 0 {
                frames.reading.entry(shape.id).or_insert(reading);
            }
            stack.extend(shape.children.iter());
        }
        Some(frames)
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/note/master_frames/tests.rs"]
mod tests;
