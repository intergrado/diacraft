//! The faces the drawing of every view is measured and drawn in: one database shared with each of its consumers, given at the start by a program
//! that reads the machine's faces (`DiacraftApp::with_fonts`), and again by a window that fetches a face (a browser): a Japanese or a Chinese one,
//! or the handwriting one.

use std::sync::Arc;

use diacraft_engine::measure::{SharedFonts, set_measure_fonts};
use diacraft_fonts::FontDb;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The page's pictures, the sheets of the Print view, a print and the list of the Font box set their text in `fonts` from now on.
    pub(crate) fn draw_in(&mut self, fonts: SharedFonts) {
        self.set_picture_source(crate::canvas::picture::PictureSource::shared(fonts.clone()));
        self.ui.theme_preview.pictures = crate::canvas::picture::Pictures::threaded(crate::canvas::render_worker::shared_drawer(fonts.clone()));
        self.ui.panes.pan_zoom.set_pictures(crate::canvas::picture::Pictures::threaded(crate::canvas::render_worker::shared_drawer(fonts.clone())));
        self.ui.print.preview =
            crate::backstage::print::print_preview::Preview::threaded_with(crate::canvas::render_worker::shared_drawer(fonts.clone()));
        self.ui.print.fonts = crate::backstage::print::PrintFonts::Shared(fonts.clone());
        let families = crate::window::font_list::shared_scan(fonts.clone());
        let families = if self.has_asset_host() { crate::window::font_list::with_handwriting(families) } else { families };
        self.ui.format.fonts = crate::window::font_list::FontList::with_scan(families);
        self.ui.format.shared = Some(fonts);
    }

    /// Does what a desktop window does when its scan of the faces ends: the drawing is measured and drawn again, in the faces the web module holds
    /// with those the window has fetched. Once the handwriting face has been asked for, it is the one fetched and not one the program carries.
    /// Nothing is written into the drawing, and there is no undo step.
    pub(crate) fn draw_in_fetched_faces(&mut self) {
        let mut db = if self.ui.handwriting.was_asked() { FontDb::bundled_without_handwriting() } else { FontDb::bundled() };
        for face in self.ui.language.han.bytes() {
            db.add_carried_han(face.to_vec());
        }
        if let Some(face) = self.ui.handwriting.bytes() {
            db.add_handwriting(face.to_vec());
        }
        let db = Arc::new(db);
        set_measure_fonts(Some(Arc::clone(&db)));
        self.draw_in(SharedFonts::ready(db));
        self.ui.edit.change_faces();
    }
}
