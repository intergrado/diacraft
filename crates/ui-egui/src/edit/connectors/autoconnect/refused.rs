//! Which masters of the open flyout BPMN does not let join its shape: asked of the engine as the strip opens, and again only when the drawing changes. Their tiles are dimmed and say why.

use diacraft_engine::FlowAsk;

use crate::app::DiacraftApp;

/// What the engine said of the masters of a flyout, for the drawing as it was.
pub(super) struct Refused {
    /// The drawing's generation and revision.
    drawing: (u64, u64),
    /// For each master, in the flyout's order, why BPMN refuses the flow to it.
    words: Vec<Option<&'static str>>,
}

impl DiacraftApp {
    /// Asks about the masters of the flyout open on `page`, unless they were asked about for the drawing as it is.
    pub(super) fn auto_ask_refused(&mut self, page: u32) {
        let drawing = (self.ui.generation, self.session.revision());
        let Some(flyout) = self.ui.edit.auto.flyout.as_ref().filter(|f| f.open) else { return };
        if flyout.refused.as_ref().is_some_and(|refused| refused.drawing == drawing) {
            return;
        }
        let (ask, from) = (FlowAsk::on(page), flyout.from);
        let words = flyout.masters.iter().map(|master| self.ask_of_master(master, |doc, made| ask.new_shape(doc, from, made))).collect();
        if let Some(flyout) = self.ui.edit.auto.flyout.as_mut() {
            flyout.refused = Some(Refused { drawing, words });
        }
    }

    /// Why BPMN refuses the master on the tile `i` of the flyout.
    pub(super) fn auto_refused(&self, i: usize) -> Option<&'static str> {
        self.ui.edit.auto.flyout.as_ref()?.refused.as_ref()?.words.get(i).copied().flatten()
    }
}
