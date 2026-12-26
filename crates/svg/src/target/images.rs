//! The pictures of an SVG: one drawn once stands where it is drawn, and one drawn in cells is defined once and shown through each.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_render::export::pixmap_png;
use diacraft_render::{ImageCell, Pixmap, Target as _};
use kurbo::Affine;

use crate::num::matrix;

use super::SvgTarget;

impl SvgTarget {
    /// Writes `image` through `place`, its pixel space to paper inches.
    pub(super) fn write_image(&mut self, image: &Pixmap, place: Affine) {
        let Some(address) = self.address_of(image) else { return };
        let Some(transform) = self.transform_of(place) else { return };
        let (w, h, href) = (image.width(), image.height(), self.href());
        self.put(&format!("<image width=\"{w}\" height=\"{h}\" transform=\"{transform}\" preserveAspectRatio=\"none\" {href}=\"{address}\"/>\n"));
    }

    /// Writes `image` to the definitions, and for each of `cells` a reference to it, cut to the cell.
    pub(super) fn write_cells(&mut self, image: &Arc<Pixmap>, cells: &[ImageCell]) {
        if cells.is_empty() {
            return;
        }
        let Some(address) = self.address_of(image) else { return };
        let (id, w, h, href) = (self.id("i"), image.width(), image.height(), self.href());
        self.put_def(&format!("<image id=\"{id}\" width=\"{w}\" height=\"{h}\" preserveAspectRatio=\"none\" {href}=\"{address}\"/>\n"));
        for cell in cells {
            let Some(transform) = self.transform_of(cell.place) else { continue };
            self.push_clip(&cell.cut);
            self.put(&format!("<use transform=\"{transform}\" {href}=\"#{id}\"/>\n"));
            self.pop_clip();
        }
    }

    /// The picture as a PNG in a data URI. `None` where nothing more is written, or it could not be encoded, which fails the export.
    fn address_of(&mut self, image: &Pixmap) -> Option<String> {
        if self.overflow {
            return None;
        }
        match pixmap_png(image) {
            Ok(png) => Some(format!("data:image/png;base64,{}", STANDARD.encode(&png))),
            Err(e) => {
                self.failed.get_or_insert(e);
                None
            }
        }
    }

    /// The matrix that takes a picture's pixels where `place` does; `None` where that is no number.
    fn transform_of(&self, place: Affine) -> Option<String> {
        let m = (self.to_px * place).as_coeffs();
        m.iter().all(|c| c.is_finite()).then(|| matrix(m))
    }

    /// The attribute that holds an address: a file of its own names it with `xlink:href`, which every reader takes; HTML has no `xlink` and reads `href`.
    fn href(&self) -> &'static str {
        if self.inline.is_some() { "href" } else { "xlink:href" }
    }
}
