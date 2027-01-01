//! What the ribbon's and the menus' data controls ask beyond their commands: the Data Graphics gallery, and Remove Data Graphic.

use std::collections::HashSet;

use diacraft_engine::draw::data_graphic::{self, definition};

use crate::app::DiacraftApp;
use crate::ribbon::spec::Ctl;

impl DiacraftApp {
    /// The verdict of a data control that its command does not give; `None` for every other control.
    pub(crate) fn data_control_verdict(&self, ctl: &Ctl) -> Option<Result<(), String>> {
        if ctl.id == "DataGraphicCalloutsGallery" {
            return Some(self.data_gallery_verdict());
        }
        // Remove Data Graphic waits for a shape selected on the page on view that has a data graphic.
        (ctl.command == Some("data_graphic.remove")).then(|| self.remove_data_graphic_verdict())
    }

    /// Whether Remove Data Graphic can run on the shapes selected, and if not why: a shape selected on the page on view has a data graphic. The answer is kept while the drawing,
    /// the page and the selection stay (`features/kept_verdicts.rs`).
    pub(crate) fn remove_data_graphic_verdict(&self) -> Result<(), String> {
        self.command_enabled("data_graphic.apply")?;
        let Some(page) = self.page_on_view() else { return Err("no document open".to_owned()) };
        let Some(doc) = self.session.document() else { return Err("no document open".to_owned()) };
        let has_graphic = self.kept_verdict(
            |answers| &mut answers.removable_graphic,
            || {
                let ids: &[u32] = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection() } else { &[] };
                let named: HashSet<u32> = ids.iter().copied().collect();
                let graphics = data_graphic::list(doc, page, None).unwrap_or_default();
                let hosts = definition::hosts_on(doc, page, None).unwrap_or_default();
                graphics.iter().any(|g| named.contains(&g.graphic) || g.shape.is_some_and(|s| named.contains(&s)))
                    || hosts.iter().any(|host| named.contains(&host.shape))
            },
        );
        if has_graphic { Ok(()) } else { Err("select a shape that has a data graphic".to_owned()) }
    }
}
