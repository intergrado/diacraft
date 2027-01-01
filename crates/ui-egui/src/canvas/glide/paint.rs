//! A frame of the shapes on their way, in the place of the page's picture.

use egui::{Painter, Rect, pos2};

use super::shapes_glide::still_away;
use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageFrame;
use crate::canvas::picture::{Coming, Purpose, lay};
use crate::window::theme::{Tokens, faded};

/// The whole of a texture.
const WHOLE: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

impl DiacraftApp {
    /// Paints the shapes on their way over the page without them. → whether it did: with none on their way the page's own picture is to be painted.
    pub(crate) fn paint_shapes_on_their_way(&self, painter: &Painter, t: &Tokens, frame: &PageFrame) -> bool {
        let Some(glide) = self.ui.glide.shapes.as_ref().filter(|glide| glide.began.is_some()) else { return false };
        let Coming::Here(pictures) = self.ui.pictures.apart(Purpose::Glide) else { return false };
        let Some((ground, covers)) = &pictures.ground else { return false };
        painter.image(ground.id(), covers.screen_rect(frame.rect, frame.scale), WHOLE, t.picture_tint);
        // What was redrawn lies under what moves: a line ends at the edge of a shape, which hides the rest of it on the way.
        if let Some((texture, part)) = &pictures.before {
            lay(painter, frame, texture, [(part, (0.0, 0.0), faded(t.picture_tint, (1.0 - glide.along) as f32))]);
        }
        let Some(pieces) = &pictures.pieces else { return true };
        let ways = glide.moves.ways.len();
        let redrawn = pictures.parts.iter().skip(ways).flatten().map(|part| (part, (0.0, 0.0), faded(t.picture_tint, glide.along as f32)));
        let moving = pictures.parts.iter().zip(&glide.moves.ways);
        let moving = moving.filter_map(|(part, way)| Some((part.as_ref()?, still_away(way.back, glide.along), t.picture_tint)));
        lay(painter, frame, pieces, redrawn.chain(moving));
        true
    }
}
