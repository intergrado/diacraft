//! The picture of a pattern that is not built in, in a list of patterns: the pattern on a rectangle, on a line or at the end of a line, drawn as a page draws it.

use diacraft_engine::formatting::Rgb;
use diacraft_render::{Renderer, View};
use egui::{Color32, ColorImage, Context, Rect, TextureOptions, Ui, Vec2, pos2};
use kurbo::Affine;

use super::offers::PatternOffer;
use crate::app::DiacraftApp;
use crate::window::theme::Tokens;

/// The most pixels of a picture's longer side.
const MOST_PIXELS: f32 = 512.0;

/// Points of the window to an inch of the paper that a line pattern or a line end is shown on.
const POINTS_PER_INCH: f32 = 72.0;

impl DiacraftApp {
    /// Paints the picture of `offer` into `rect`, its line in `ink`: drawn once for each state of the pattern and kept with the icons of the stencils' masters. → whether there was one to paint.
    pub(crate) fn paint_pattern_picture(&mut self, ui: &Ui, rect: Rect, offer: &PatternOffer, ink: Color32) -> bool {
        // A row that is scrolled out of view is not drawn for.
        if !ui.is_rect_visible(rect) {
            return true;
        }
        let scale = ui.ctx().pixels_per_point();
        let size = rect.size();
        let measures = [size.x, size.y, scale].map(|side| side.to_string());
        let ink_of = ink.to_hex();
        let key = ["pattern", &offer.master.key(), &offer.version, &measures.join(" "), &ink_of].join("\u{1}");
        if !self.ui.stencils.icons.contains_key(&key) {
            let image = self.pattern_image(offer, size, scale, ink);
            let bytes = image.as_ref().map_or(0, |image| image.pixels.len().saturating_mul(4));
            let texture = image.map(|image| load(ui.ctx(), &key, image));
            self.ui.stencils.icons.insert(key.clone(), texture, bytes);
        }
        let Some(Some(texture)) = self.ui.stencils.icons.get(&key) else { return false };
        ui.painter().image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Tokens::get(ui.ctx()).picture_tint);
        true
    }

    /// The pattern drawn on nothing, `size` points large at `scale` pixels to a point.
    fn pattern_image(&self, offer: &PatternOffer, size: Vec2, scale: f32, ink: Color32) -> Option<ColorImage> {
        let id = offer.master.id.parse().ok()?;
        let paper = (f64::from(size.x / POINTS_PER_INCH), f64::from(size.y / POINTS_PER_INCH));
        let sample = self.session.pattern_sample(offer.master.stencil.as_deref()?, id, paper, Rgb(ink.r(), ink.g(), ink.b()))?;
        let side = |points: f32| (points * scale).round().clamp(1.0, MOST_PIXELS) as u32;
        let (width, height) = (side(size.x), side(size.y));
        let (across, up) = (f64::from(width) / sample.width, f64::from(height) / sample.height);
        let view = View { to_px: Affine::new([across, 0.0, 0.0, -up, 0.0, f64::from(height)]), width, height };
        let mut renderer = Renderer::new();
        renderer.set_paper(None);
        let drawn = renderer.render(&sample.document, sample.page, &view);
        let pixels = [usize::try_from(drawn.width).ok()?, usize::try_from(drawn.height).ok()?];
        let whole = pixels[0].checked_mul(pixels[1])?.checked_mul(4)?;
        (drawn.rgba_premul.len() == whole).then(|| ColorImage::from_rgba_premultiplied(pixels, &drawn.rgba_premul))
    }
}

fn load(ctx: &Context, key: &str, image: ColorImage) -> egui::TextureHandle {
    ctx.load_texture(key, image, TextureOptions::LINEAR)
}
