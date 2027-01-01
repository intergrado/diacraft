//! The preview on the page of the master of the flyout that the pointer or the keyboard is on: where `connector.autoconnect` would put its shape.

use std::sync::Arc;

use diacraft_engine::snap::{drop_copy, drop_preview};

use super::{Asked, Ghost, Side};
use crate::app::DiacraftApp;
use crate::stencils::MasterInfo;

impl DiacraftApp {
    /// The preview of master `i` of the open flyout: where `connector.autoconnect` would put its shape, which the engine's `autoconnect_centre` says, or for a page-sized master the page
    /// ([`Self::page_sized_ghost`]).
    pub(super) fn auto_ghost(&mut self, page: u32, from: u32, side: Side, i: usize) -> Option<Ghost> {
        let (master, outline) = {
            let f = self.ui.edit.auto.flyout.as_ref()?;
            (f.masters.get(i)?.clone(), f.outlines.get(i).cloned().flatten())
        };
        if let Some(ghost) = self.page_sized_ghost(page, i, &master) {
            return Some(ghost);
        }
        let doc = self.session.document()?;
        let per_inch = self.ui.edit.scene.as_ref().filter(|s| s.page == page)?.per_inch;
        let (w, h) = (master.width.max(0.0), master.height.max(0.0));
        // The shape made beside a row of a class stands beside the class, which the command joins it to.
        let beside = diacraft_engine::draw::glue_shape(doc, page, from);
        let centre = diacraft_engine::draw::autoconnect_centre(doc, page, beside, side.dir(), (w, h))?;
        let ghost = Ghost { centre: (centre.0 / per_inch, centre.1 / per_inch), size: (w / per_inch, h / per_inch), outline };
        (ghost.centre.0.is_finite() && ghost.centre.1.is_finite()).then_some(ghost)
    }

    /// The preview of master `i` of the open flyout where it is page-sized: the page's size on its middle, where the click makes it, with the master's figure at that size.
    /// `None` for any other master. The engine's drop on a copy of the drawing says which it is; it is asked once for each tile and drawing, and what it showed is
    /// kept with the flyout.
    fn page_sized_ghost(&mut self, page: u32, i: usize, master: &MasterInfo) -> Option<Ghost> {
        let drawing = (self.ui.generation, self.session.revision());
        let known = self.ui.edit.auto.flyout.as_ref()?.asked.iter().find(|a| a.tile == i && a.drawing == drawing);
        if let Some(known) = known {
            return known.ghost.clone();
        }
        let ghost = self.ask_page_sized_ghost(page, master);
        let f = self.ui.edit.auto.flyout.as_mut()?;
        f.asked.retain(|a| a.tile != i);
        f.asked.push(Asked { tile: i, drawing, ghost: ghost.clone() });
        ghost
    }

    /// What [`Self::page_sized_ghost`] keeps, asked of the engine.
    fn ask_page_sized_ghost(&self, page: u32, master: &MasterInfo) -> Option<Ghost> {
        let (width, height) = self.page_settings_now(page)?.size;
        let middle = (width / 2.0, height / 2.0);
        let preview = self.ask_of_master(master, |doc, made| drop_preview(doc, page, made, middle))?;
        if !preview.page_sized() {
            return None;
        }
        let outline = self.ask_of_master(master, |doc, made| {
            let (copy, id) = drop_copy(doc, page, made, middle, None)?;
            crate::stencils::figure_of_shape(&copy, page, id).map(Arc::new)
        });
        Some(Ghost { centre: middle, size: (preview.width(), preview.height()), outline })
    }
}
