//! The activity an event being dragged would attach to, as the tests read it, behind the `test-support` feature.

use diacraft_engine::draw::attached::AttachPlace;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The place whose highlight is up: a tile's, or that of the event being moved. What the tests read.
    pub fn attach_places(&self) -> Option<AttachPlace> {
        if let Some(tile) = self.ui.edit.tile_landing.as_ref() {
            return tile.attach();
        }
        self.ui.edit.gesture.as_ref().filter(|g| g.active).and_then(|g| g.landing.attach)
    }
}
