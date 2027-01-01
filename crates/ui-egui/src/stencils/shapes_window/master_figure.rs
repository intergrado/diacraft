//! A master's own outline, read once and kept with the tiles' figures: for its tile, and for the preview of where it would be dropped.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::stencil::store::{self, LoadState};
use diacraft_engine::stencil::{Units, bundled_rows};
use diacraft_engine::template::system_units;
use serde_json::json;

use super::document_stencil::DOCUMENT_STENCIL;
use crate::app::DiacraftApp;
use crate::stencils::scratch::bundled_held_as;
use crate::stencils::{self, MasterInfo, Scratch};
use crate::window::icon_image;

/// What asking for the figure of a master found: the figure, that there is none to be had, or that it cannot be had yet.
enum Figured {
    Made(Arc<stencils::Figure>),
    CannotBe,
    Later,
}

impl DiacraftApp {
    /// The units that a master dropped now would have: those of the page on view, and with no drawing those a new drawing takes.
    pub(crate) fn tile_units(&mut self) -> Units {
        let page = self.current_page();
        self.document_on_view().zip(page).map_or_else(system_units, |(doc, page)| Units::of_page(doc, page))
    }

    /// What the figure of `master` for a page of `units` is kept under: a master of the program's own may take another form on a page of the other units, and has a figure for
    /// each; a master of a person's file or of the drawing is the same on every page.
    pub(crate) fn figure_kept_as(master: &MasterInfo, units: Units) -> String {
        let of_the_program = master.stencil.as_deref().is_none_or(|id| bundled_rows::find(id).is_some());
        if of_the_program { format!("{}\u{2}{}", master.key(), units.word()) } else { master.key() }
    }

    /// A master's own outline on the page on view, for its tile and for the preview of where it would be dropped.
    pub(crate) fn outline_of(&mut self, master: &MasterInfo) -> Option<Arc<stencils::Figure>> {
        let units = self.tile_units();
        self.outline_in(master, units)
    }

    /// The outline of `master` as a drop on a page of `units` makes it (read once for each system of units, and kept with the tiles' figures). `None` where there is none, or it
    /// cannot be read yet.
    pub(crate) fn outline_in(&mut self, master: &MasterInfo, units: Units) -> Option<Arc<stencils::Figure>> {
        let key = Self::figure_kept_as(master, units);
        if !self.ui.stencils.figures.contains_key(&key) {
            let made = match self.figure_of_master(master, units) {
                Figured::Made(figure) => Some(figure),
                Figured::CannotBe => None,
                Figured::Later => return None,
            };
            let bytes = made.as_ref().map_or(0, |figure| figure.held_bytes());
            self.ui.stencils.figures.insert(key.clone(), made, bytes);
        }
        self.ui.stencils.figures.get(&key).cloned().flatten()
    }

    /// The texture of a master's icon, if the engine has one and it is of a kind `icon_image` reads.
    pub(in crate::stencils) fn icon_texture(&self, ctx: &egui::Context, master: &MasterInfo, key: &str) -> Option<egui::TextureHandle> {
        let stencil = self.session.stencils().get(master.stencil.as_deref()?)?;
        let entry = stencil.find(&master.id)?;
        let (format, bytes) = stencil.icon_bytes(entry).ok()?;
        let pixels = icon_image::decode(format.word(), &bytes)?;
        let image = egui::ColorImage::from_rgba_premultiplied([pixels.width, pixels.height], &pixels.premultiplied());
        Some(ctx.load_texture(format!("master-icon-{key}"), image, egui::TextureOptions::LINEAR))
    }

    /// The figure of a master from its own outline: a built-in master on a scratch drawing, a master of a stencil in a session of its own that has the stencil open as the window's session
    /// holds it ([`Figured::CannotBe`] when the window's session does not have it). **No stencil is read in a frame for this**: a stencil file's model is the one the window read when the file
    /// was opened, so a file that is gone and a link put in its place change nothing here, and a bundled stencil the window's session does not hold is read beside the window's thread
    /// (`tile_reads.rs`): the answer is [`Figured::Later`] until it has been. One that was refused room because a file was being read (`diacraft_engine::memory`) is not remembered as one that
    /// cannot be read, and it is asked for once more when no read holds the budget.
    fn figure_of_master(&mut self, master: &MasterInfo, units: Units) -> Figured {
        let Some(id) = &master.stencil else {
            // A master of a stencil whose file the browser has not fetched is a box for now, and asked for again once the file is here (a search result, the Quick Shapes).
            if let Some(file) = store::file_of(&master.id)
                && self.stencil_file_state(file) != LoadState::Ready
            {
                return Figured::Later;
            }
            let figure = stencils::figure_in(&mut Session::new(), None, master, &json!({"units": units.word()}));
            return figure.map_or(Figured::CannotBe, |figure| Figured::Made(Arc::new(figure)));
        };
        // The drawing's own masters are drawn from the drawing: no scratch session holds them.
        if id == DOCUMENT_STENCIL {
            return self.document_figure(master).map_or(Figured::CannotBe, Figured::Made);
        }
        if !self.read_for_tile(master) {
            return Figured::Later;
        }
        let reading = diacraft_engine::memory::reserved() > 0;
        if !reading {
            self.ui.stencils.deferred.clear();
        }
        let bundled = bundled_rows::find(id).is_some();
        let held = if bundled { bundled_held_as(id, units) } else { id.clone() };
        if !self.ui.stencils.scratch.contains_key(&held) {
            if self.ui.stencils.deferred.contains(id) {
                return Figured::Later;
            }
            self.ui.stencils.scratch_opens = self.ui.stencils.scratch_opens.saturating_add(1);
            // The model the window's session holds is taken, a stencil file's and a bundled stencil's; a bundled stencil it holds none of is opened by its id.
            let opened = if bundled { Scratch::open_bundled_in(id, &self.session, units) } else { Scratch::open_file(id, &self.session) };
            if bundled && opened.is_none() && diacraft_engine::memory::reserved() > 0 {
                self.ui.stencils.deferred.insert(id.clone());
                return Figured::Later;
            }
            self.ui.stencils.scratch.insert(held.clone(), opened);
        }
        match self.ui.stencils.scratch.get_mut(&held).and_then(Option::as_mut).and_then(|scratch| scratch.figure(master)) {
            Some(figure) => Figured::Made(Arc::new(figure)),
            None => Figured::CannotBe,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/master_figure/tests.rs"]
mod tests;
