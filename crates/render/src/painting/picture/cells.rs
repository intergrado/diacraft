//! A picture on a face seen in perspective, drawn in cells that follow the face (`shape-effects.md`).

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::SheetRef;
use kurbo::{Affine, BezPath, Rect, Shape as _};
use vello_cpu::Pixmap;

use crate::frames::frame::Frame;
use crate::painting::effects::three_d::{Grid, Homography};
use crate::painting::target::{Layer, Paint, Target};

use super::adjust;

/// The face of a shape, seen in perspective, that its picture is on.
pub(crate) struct SeenPlane<'a> {
    /// The flat page to where the face is seen.
    pub warp: &'a Homography,
    /// The shape's frame to the flat page, in paper inches.
    pub flat: Affine,
}

impl SeenPlane<'_> {
    /// `local`, a path in the shape's frame, where it is seen on paper; `None` for one of too many points.
    pub(crate) fn carried(&self, local: &BezPath) -> Option<BezPath> {
        self.warp.warp(&(self.flat * local.clone()))
    }
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws `raster`, the picture of the shape of the sheet `sheet` as decoded, on the face `plane`, cut to `cut` on paper. `in_frame` takes its pixels to the shape's frame, and `part` of them
    /// can show. `false` where the picture is to go by the straight map of the face's middle: the target would write it out for each cell, the finest grid is not fine
    /// enough, or the frame has not the room for it.
    pub(super) fn draw_in_cells(
        &mut self,
        (sheet, raster): (&SheetRef, &Arc<Pixmap>),
        (plane, in_frame): (&SeenPlane<'_>, Affine),
        (part, cut): (Rect, &BezPath),
        who: &dyn Fn() -> String,
    ) -> bool {
        if !self.canvas.shares_images() {
            return false;
        }
        // The frame shows none of the picture.
        if !(part.width() > 0.0 && part.height() > 0.0) {
            return true;
        }
        let (to_px, view, fine) = (self.canvas.to_px(), self.canvas.pixel_rect(), self.canvas.blur_pixels_per_unit());
        let grid = Grid { flat: plane.flat * in_frame, warp: plane.warp, to_px, view, fine };
        let Some(cells) = grid.cells(part) else { return false };
        // Drawing a cell is the work of drawing the part of the picture that it shows.
        let work_of = |part: Rect, place: Affine| self.image_work(part.width(), part.height(), place * Affine::translate(part.origin().to_vec2()));
        let work = cells.iter().map(|cell| work_of(cell.part, cell.place)).fold(0, u64::saturating_add);
        // Two cells share the pixel at their edge. So a picture that its `Transparency` lets the page through is drawn whole, and faded as one.
        let opacity = adjust::opacity(self.cx, sheet);
        let faded = Layer { area: cut.bounding_box(), reach: 0.0, outside: false, opacity: f64::from(opacity) / f64::from(adjust::OPAQUE) };
        let whole = opacity == adjust::OPAQUE;
        if !(whole || self.takes_faded(&faded, who)) || work > self.work_left() || !self.charge(work, who) {
            return false;
        }
        if whole {
            self.canvas.push_clip(cut);
            self.canvas.image_cells(raster, &cells);
            self.canvas.pop_clip();
        } else {
            self.canvas.push_mask(&faded);
            self.canvas.fill(cut, &Paint::Solid(Rgba::WHITE), true);
            self.canvas.mask_content();
            self.canvas.image_cells(raster, &cells);
            self.canvas.pop_mask();
        }
        true
    }
}
