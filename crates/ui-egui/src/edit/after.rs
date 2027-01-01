//! The preview of a finished edit, kept until the picture of the page shows it.

use std::time::Duration;

use super::geom::P;
use super::overlay;
use crate::app::DiacraftApp;

/// How long a preview of a finished edit is kept waiting for the picture that shows it. After this the picture is trusted to be late and
/// the preview goes.
const PREVIEW_PATIENCE: Duration = Duration::from_millis(1500);

/// A finished edit whose result the picture on the screen does not show yet: the outlines are painted where the shapes now are.
pub(super) struct After {
    pub(super) page: u32,
    pub(super) revision: u64,
    pub(super) paths: Vec<Vec<P>>,
    /// When the edit finished, by the window's clock.
    pub(super) since: Duration,
}

impl DiacraftApp {
    /// Remembers where `ids` now are, so their outlines stay painted until the picture of the new revision is on the screen.
    pub(crate) fn keep_preview(&mut self, page: u32, ids: &[u32]) {
        self.ensure_scene(page);
        let revision = self.session.revision();
        let paths: Vec<Vec<P>> = match &self.ui.edit.scene {
            Some(scene) => overlay::paint::kept_paths(scene, self.session.document(), ids),
            None => Vec::new(),
        };
        self.ui.edit.after = (!paths.is_empty()).then(|| After { page, revision, paths, since: self.clock.now() });
    }

    /// Drops the preview of an edit once the picture shows it (or has been late long enough).
    pub(super) fn settle_preview(&mut self, ctx: &egui::Context, page: u32) {
        let Some(after) = &self.ui.edit.after else { return };
        let shown = self.ui.pictures.image(page).is_some_and(|image| image.revision >= after.revision);
        let stale = self.clock.now().saturating_sub(after.since) > PREVIEW_PATIENCE || after.page != page || after.revision > self.session.revision();
        if shown || stale {
            self.ui.edit.after = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }
}
