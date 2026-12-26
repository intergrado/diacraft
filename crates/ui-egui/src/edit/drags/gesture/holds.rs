//! What the move locks do to a move as it is dragged.

use std::sync::Arc;

use diacraft_engine::draw::move_lock::{DragHolds, drag_holds};

use super::{Gesture, Landing};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Where the move locks let each shape go, read once for the drag (again if the drawing changes), and the snap's marks that the ghosts still bear out. A copy-drag takes no
    /// lock. The release sends the pointer's own distance: the engine holds each shape and says why.
    pub(super) fn land_holds(&self, page: u32, g: &mut Gesture, ids: &[u32], copy: bool, out: &mut Landing) {
        let key = (self.ui.generation, self.session.revision());
        if g.holds.as_ref().is_none_or(|(read, _)| *read != key) {
            let holds = match self.session.document() {
                Some(doc) if !copy => drag_holds(doc, page, &self.moving_of(ids)).unwrap_or_default(),
                _ => DragHolds::default(),
            };
            g.holds = Some((key, Arc::new(holds)));
        }
        if let Some((_, holds)) = &g.holds {
            out.marks = holds.marks(std::mem::take(&mut out.marks));
        }
    }
}
