//! A stencil's file came while the flyout is open: what the flyout worked out without it, a preview outline and the engine's answer about a page-sized master, is worked out again.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The open flyout forgets what it asked of the engine and works out the outlines that are still `None`, so that its preview is right in the next frame.
    pub(crate) fn autoconnect_file_arrived(&mut self) {
        let Some(flyout) = self.ui.edit.auto.flyout.as_mut() else { return };
        flyout.asked.clear();
        let missing: Vec<_> = flyout
            .masters
            .iter()
            .zip(&flyout.outlines)
            .enumerate()
            .filter(|(_, (_, outline))| outline.is_none())
            .map(|(i, (master, _))| (i, master.clone()))
            .collect();
        for (i, master) in missing {
            let outline = self.outline_of(&master);
            if let Some(slot) = self.ui.edit.auto.flyout.as_mut().and_then(|f| f.outlines.get_mut(i)) {
                *slot = outline;
            }
        }
    }
}
