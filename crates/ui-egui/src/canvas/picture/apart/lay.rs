//! Laying the parts of a picture of shapes alone over the page.

use egui::{Color32, Mesh, Painter, TextureHandle, vec2};

use super::PartImage;
use crate::canvas::page_drawing::PageFrame;
use crate::edit::geom::P;

/// Lays `parts` of `texture` on the page, each as far from its place as it says, in paper inches, and in its tint.
pub(crate) fn lay<'a>(painter: &Painter, frame: &PageFrame, texture: &TextureHandle, parts: impl IntoIterator<Item = (&'a PartImage, P, Color32)>) {
    let mut mesh = Mesh::with_texture(texture.id());
    for (part, away, tint) in parts {
        let place = part.covers.screen_rect(frame.rect, frame.scale);
        let rect = place.translate(vec2((away.0 * frame.scale) as f32, (-away.1 * frame.scale) as f32));
        if rect.is_finite() {
            mesh.add_rect_with_uv(rect, part.uv, tint);
        }
    }
    if !mesh.is_empty() {
        painter.add(mesh);
    }
}
