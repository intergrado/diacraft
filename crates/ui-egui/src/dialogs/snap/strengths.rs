//! The snap strengths of the dialog are the person's: where its boxes start from, and what OK does with them.

use diacraft_engine::snap::{SnapSettings, Strength};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// `settings` with the strengths the person has. A program's `snap.set` changes the session's and never theirs, so the boxes show theirs.
    pub(super) fn with_persons_strengths(&self, mut settings: SnapSettings) -> SnapSettings {
        if let Some(profile) = self.prefs() {
            settings.strength = profile.get().engine.snap.into();
        }
        settings
    }

    /// OK is the person's word: what the boxes show holds in every drawing, and what was changed (`before`, then `chosen`) is kept with the person's settings.
    pub(super) fn keep_strengths(&mut self, (before, chosen): (Strength, Strength)) {
        self.session.set_snap_strength(chosen);
        if before != chosen
            && let Some(profile) = self.prefs_mut()
        {
            profile.update(|prefs| prefs.engine.snap = chosen.into());
        }
    }
}
