//! The ghost of a master held over the tile of a window behind whose page has other units: a release there makes that page's form of the master, so the ghost has its box and its figure
//! (`into_window.rs`).

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::snap::drop_preview;
use diacraft_engine::stencil::Units;
use egui::Context;

use super::{PAGE_SIZED_GHOST, TileShape, TileShapeKept};
use crate::app::DiacraftApp;
use crate::state::drawings::Tab;
use crate::stencils::MasterInfo;

impl DiacraftApp {
    /// The box of the drop in the window behind that `master` is held over, worked out once while it is held there. `None` over no such window, over one whose page has the units
    /// of the page on view (the ghost of that page does), and where the drop cannot be made.
    pub(super) fn shape_behind(&mut self, ctx: &Context, master: &MasterInfo) -> Option<TileShape> {
        let tab = self.master_would_land_in(ctx)?;
        let front = self.tile_units();
        let (doc, page, revision) = self.page_of_window(tab)?;
        let units = Units::of_page(doc, page);
        if units == front {
            return None;
        }
        // No key of the page on view holds a `\u{2}`.
        let key = (format!("{}\u{2}{tab:?}", master.key()), page, self.ui.generation, revision, self.ui.stencil_files.arrivals);
        if let Some(kept) = self.ui.edit.tile_shape.as_ref().filter(|kept| kept.key == key) {
            return Some(kept.shape.clone());
        }
        // The box is the same wherever the drop is made on the copy.
        let at = (PAGE_SIZED_GHOST, PAGE_SIZED_GHOST);
        let preview = self.ask_of_master_in(doc, master, |doc, made| drop_preview(doc, page, made, at))?;
        let page_sized = preview.page_sized();
        let figure = if page_sized { self.square_figure(doc, page, master) } else { None };
        let (width, height) = (preview.width(), preview.height());
        let shape = TileShape { preview: Some(Arc::new(preview)), page_sized, figure, seats: None, lanes: None, width, height, units };
        self.ui.edit.tile_shape = Some(TileShapeKept { key, shape: shape.clone() });
        Some(shape)
    }

    /// The drawing and page that the window `tab` shows, whichever drawing is in front, and the revision of its session.
    fn page_of_window(&self, tab: Tab) -> Option<(&Document, u32, u64)> {
        let (session, views, held) = if self.drawings.front() == Some(tab.drawing) {
            (&self.session, &self.ui.drawing_views, self.ui.page)
        } else {
            let parked = self.drawings.parked(tab.drawing)?;
            (parked.session(), parked.views(), parked.page())
        };
        let document: &Document = session.document_in(&views.document_of(tab.view).to_string())?;
        Some((document, views.page_of(tab.view, held)?, session.revision()))
    }
}
