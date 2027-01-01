//! What the move locks do to a move as it is dragged.

use std::sync::Arc;

use diacraft_engine::draw::move_lock::{DragHolds, copy_holds, drag_holds};

use egui::Modifiers;

use super::{Gesture, Landing, Mode};
use crate::app::DiacraftApp;

impl Gesture {
    /// Reads the copy key of this frame. A change works the landing out again at the next `land`, even with the pointer still.
    pub(in crate::edit) fn set_copy_key(&mut self, mods: Modifiers) {
        if let Mode::Move { copy, .. } = &mut self.mode {
            let key = super::phases::copying(mods);
            if *copy != key {
                *copy = key;
                self.landing = Landing::default();
            }
        }
    }
}

impl DiacraftApp {
    /// Where the move locks let each shape go, read once for the drag (again if the drawing or the copy key changes), and the snap's marks that the ghosts still bear out; with it what goes
    /// along. A copy-drag takes no lock. The release sends the pointer's own distance: the engine holds each shape and says why.
    pub(super) fn land_holds(&self, page: u32, g: &mut Gesture, ids: &[u32], copy: bool, out: &mut Landing) {
        let key = (self.ui.generation, self.session.revision(), copy);
        if g.holds.as_ref().is_none_or(|(read, _)| *read != key) {
            let holds = match self.session.document() {
                Some(doc) if copy => copy_holds(doc, page, ids).unwrap_or_default(),
                Some(doc) => drag_holds(doc, page, &self.moving_of(ids)).unwrap_or_default(),
                None => DragHolds::default(),
            };
            g.holds = Some((key, Arc::new(holds)));
        }
        if let Some((_, holds)) = &g.holds {
            out.marks = holds.marks(std::mem::take(&mut out.marks));
        }
    }
}
