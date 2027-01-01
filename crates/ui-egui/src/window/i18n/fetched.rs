//! The interface catalog of a window whose program carries none (the web build): asked for when the window shows its language, and English is shown until it is here.
//! A language of Japanese or Chinese letters needs its face too, and its words are not shown before both have come, so that no box is ever drawn.
//! The face goes to the drawing as well (`window/fonts/drawing.rs`).
//!
//! The files are the site's, fetched like its other assets. A catalog or a face that cannot be had is said once on the status bar, and the window stays in English.

use diacraft_i18n::{has_rows, provide, tl};
use egui::Context;

use crate::app::DiacraftApp;
use crate::host::asset_host::{Asset, Fetch, HanFace};

impl DiacraftApp {
    /// Before a frame: the catalog of the language the window shows is asked for, and put in place when it is here.
    pub(crate) fn advance_catalog(&mut self, ctx: &Context) {
        self.follow_han_order(ctx);
        let code = self.display_language_code();
        self.fetch_catalog(ctx, code);
    }

    /// Asks the window's host for the catalog of `code`, and for the face of its letters where it needs one, and puts the catalog in place when the window can draw it. A window with no
    /// host has none to fetch: the program carries its catalogs and faces.
    pub(crate) fn fetch_catalog(&mut self, ctx: &Context, code: &'static str) {
        if has_rows(code) || !self.has_asset_host() || self.ui.language.unfetched.contains(&code) {
            return;
        }
        let Some(asset) = Asset::catalog(code) else { return };
        let face = self.fetch_face(ctx, code);
        let catalog = self.assets.get(ctx, asset);
        let taken = match (face, catalog) {
            (Err(words), _) | (_, Fetch::Failed(words)) => Err(words),
            (Ok(false), _) | (_, Fetch::Waiting) => return,
            (Ok(true), Fetch::Ready(bytes)) => {
                std::str::from_utf8(bytes.as_slice()).map_err(|_| "it is not UTF-8 text".to_owned()).and_then(|text| provide(code, text))
            }
        };
        self.assets.taken(asset);
        if let Err(words) = taken {
            log::warn!("the translation of `{code}` could not be had: {words}");
            self.ui.language.unfetched.push(code);
            self.set_notice(&tl!("The translation could not be loaded ({why}). DiaCraft shows English.").replace("{why}", &words));
            return;
        }
        self.ui.language.seen = None;
        self.resolve_language();
        ctx.request_repaint();
    }

    /// Asks for the face the language `code` needs and gives it to the window's fonts when it has come. `Ok(true)` when the window can draw the language: it needs no face, or the face
    /// has been in its fonts for a frame.
    fn fetch_face(&mut self, ctx: &Context, code: &str) -> Result<bool, String> {
        let Some(face) = HanFace::of_language(code) else { return Ok(true) };
        if self.ui.language.han.holds(face) {
            return Ok(self.ui.language.han.drawable(ctx));
        }
        match self.assets.get(ctx, Asset::Face(face)) {
            Fetch::Waiting => Ok(false),
            Fetch::Failed(words) => Err(words),
            Fetch::Ready(bytes) => {
                let taken = self.ui.language.han.take(ctx, face, bytes.as_slice());
                self.assets.taken(Asset::Face(face));
                if !taken {
                    return Err("the typeface file cannot be read".to_owned());
                }
                self.draw_in_fetched_faces();
                // The frame after this one draws with the face, and that one puts the words in place.
                ctx.request_repaint();
                Ok(false)
            }
        }
    }
}
