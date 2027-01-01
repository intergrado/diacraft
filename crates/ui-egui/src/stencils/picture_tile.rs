//! The tile of a stencil file's master whose shapes show pictures: the master dropped on a drawing of the stencil's own session and drawn as a page draws it.

use diacraft_engine::Session;
use diacraft_render::{Renderer, View};
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use kurbo::Affine;
use serde_json::json;

use crate::DiacraftApp;
use crate::edit::scene::Scene;

use super::{MasterInfo, Scratch, drawn};

/// The longer side of a tile's picture, in pixels: a tile is 72 points, and a screen has up to two pixels to a point.
const SIDE: f64 = 144.0;

impl DiacraftApp {
    /// The texture of `master`'s own drawing, for a master of an open stencil file whose shapes show a picture. `None` for any other master, and for one that a drop refuses.
    pub(super) fn picture_texture(&mut self, ctx: &Context, master: &MasterInfo, key: &str) -> Option<TextureHandle> {
        if !self.shows_a_picture(master) {
            return None;
        }
        let id = master.stencil.as_deref()?;
        if !self.ui.stencils.scratch.contains_key(id) {
            self.ui.stencils.scratch_opens = self.ui.stencils.scratch_opens.saturating_add(1);
            let opened = Scratch::open_file(id, &self.session);
            self.ui.stencils.scratch.insert(id.to_owned(), opened);
        }
        let image = self.ui.stencils.scratch.get_mut(id)?.as_mut()?.picture(master)?;
        Some(ctx.load_texture(format!("master-picture-{key}"), image, TextureOptions::LINEAR))
    }

    /// Whether `master` is of an open stencil file and its shapes show a picture.
    pub(super) fn shows_a_picture(&self, master: &MasterInfo) -> bool {
        let Some(id) = master.stencil.as_deref() else { return false };
        diacraft_engine::stencil::bundled_rows::find(id).is_none()
            && self.session.stencils().get(id).and_then(|stencil| stencil.find(&master.id)).is_some_and(|entry| entry.pictured)
    }
}

/// `master` of the stencil file `stencil`, dropped on a new drawing of `session` and drawn on nothing, with its box as large as the picture.
pub(super) fn picture_in(session: &mut Session, stencil: &str, master: &MasterInfo) -> Option<ColorImage> {
    session.execute("file.new", &json!({})).ok()?;
    let page = session.document()?.pages.iter().next()?.id;
    let dropped = session.execute("shape.drop", &json!({"stencil": stencil, "master": master.id, "page": page, "x": 5.0, "y": 4.0})).ok()?;
    let id = u32::try_from(dropped.get("id")?.as_u64()?).ok()?;
    let doc = session.document()?;
    let scene = Scene::build_all(doc, page, session.revision())?;
    let (((left, bottom), (right, top)), _) = drawn(&scene, &[scene.get(id)?]);
    let (width, height) = (right - left, top - bottom);
    let scale = SIDE / width.max(height);
    if !(scale.is_finite() && scale > 0.0 && width >= 0.0 && height >= 0.0) {
        return None;
    }
    let view =
        View { to_px: Affine::new([scale, 0.0, 0.0, -scale, -left * scale, top * scale]), width: side(width * scale), height: side(height * scale) };
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    let rendered = renderer.render(doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    Some(ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul))
}

/// A side of `length` pixels as a whole number of them, one at least and [`SIDE`] at most.
fn side(length: f64) -> u32 {
    length.round().clamp(1.0, SIDE) as u32
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/picture_tile/tests.rs"]
mod tests;
