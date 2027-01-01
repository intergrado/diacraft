//! The pictures of a page in parts, made into the window's images on the worker's thread.

use diacraft_render::Pieces;
use egui::ColorImage;

use super::Drawn;
use crate::canvas::render_worker::make_image;

/// The pictures of an [`Apart`](super::Apart), made into the window's images on the worker's thread.
pub(crate) struct ApartImages {
    /// The page without them; `None` where it was not asked for.
    pub(crate) ground: Option<ColorImage>,
    /// The shapes alone, with where each part stands.
    pub(crate) pieces: Option<(ColorImage, Pieces)>,
    /// The shapes as they were, in one part.
    pub(crate) before: Option<(ColorImage, Pieces)>,
}

impl ApartImages {
    /// The images of `drawn`; `None` where a picture is missing or not whole.
    pub(crate) fn of(drawn: Drawn) -> Option<ApartImages> {
        if !drawn.is_whole() {
            return None;
        }
        let image = |mut pieces: Pieces| make_image(&mut pieces.picture).0.map(|image| (image, pieces));
        let ground = match drawn.ground {
            Some(mut ground) => Some(make_image(&mut ground).0?),
            None => None,
        };
        Some(ApartImages { ground, pieces: image(drawn.pieces), before: drawn.before.and_then(image) })
    }
}
