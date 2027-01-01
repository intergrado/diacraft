//! A picture on a face seen in perspective, drawn in cells that follow the face (`shape-effects.md`).

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Media, SheetRef};
use kurbo::{Affine, BezPath, Rect, Shape as _};
use vello_cpu::Pixmap;

use crate::frames::frame::Frame;
use crate::painting::effects::three_d::{Grid, Homography};
use crate::painting::target::{ImageCell, Layer, Paint, Target};

use super::adjust;
use super::reduced::Kept;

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
    /// Draws `raster`, the picture `media` of the shape of the sheet `sheet` as decoded, on the face `plane`, cut to `cut` on paper. `in_frame` takes its pixels to the shape's frame, and `part` of them
    /// can show. `false` where the picture is to go by the straight map of the face's middle: the target would write it out for each cell, the finest grid is not fine
    /// enough, or the frame has not the room for it.
    pub(super) fn draw_in_cells(
        &mut self,
        (sheet, media, raster): (&SheetRef, &Arc<Media>, &Arc<Pixmap>),
        (plane, in_frame): (&SeenPlane<'_>, Affine),
        (part, cut): (Rect, &BezPath),
        veil: Option<Rgba>,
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
        let clear = raster.data_as_u8_slice().as_chunks::<4>().0.iter().any(|pixel| pixel[3] != adjust::OPAQUE);
        if !((whole && !clear) || self.takes_faded(&faded, who)) || work > self.work_left() {
            return false;
        }
        let mut pictured = self.pictures_of_cells(Kept { media, opacity: adjust::OPAQUE }, raster, cells, work, who);
        if !self.charge(work, who) {
            return false;
        }
        if let Some(veil) = veil {
            for (picture, _) in &mut pictured {
                *picture = Arc::new(adjust::lit_pixmap(picture, veil));
            }
        }
        if clear {
            let split: Vec<_> = pictured
                .iter()
                .map(|(picture, cells)| {
                    let (grey, colour) = adjust::split_pixmap(picture);
                    (Arc::new(grey), Arc::new(colour), cells.as_slice())
                })
                .collect();
            self.canvas.push_clip(cut);
            self.canvas.push_mask(&faded);
            for (grey, _, cells) in &split {
                self.canvas.image_cells(grey, cells);
            }
            self.canvas.mask_content();
            for (_, colour, cells) in &split {
                self.canvas.image_cells(colour, cells);
            }
            self.canvas.pop_mask();
            self.canvas.pop_clip();
            return true;
        }
        if whole {
            self.canvas.push_clip(cut);
        } else {
            self.canvas.push_mask(&faded);
            self.canvas.fill(cut, &Paint::Solid(Rgba::WHITE), true);
            self.canvas.mask_content();
        }
        for (picture, cells) in &pictured {
            self.canvas.image_cells(picture, cells);
        }
        if whole {
            self.canvas.pop_clip();
        } else {
            self.canvas.pop_mask();
        }
        true
    }

    /// `cells` of the picture `raster`, grouped by the smaller copy each is painted from: a part of the face far away shows more of its pixels to one of
    /// the target's than a near one, and is painted from a smaller copy. A cell's part and place are those of the copy.
    fn pictures_of_cells(
        &mut self,
        kept: Kept<'_>,
        raster: &Arc<Pixmap>,
        cells: Vec<ImageCell>,
        draw: u64,
        who: &dyn Fn() -> String,
    ) -> Vec<(Arc<Pixmap>, Vec<ImageCell>)> {
        let mut levels: BTreeMap<(u8, u8), Vec<ImageCell>> = BTreeMap::new();
        for cell in cells {
            levels.entry(self.steps_of(raster, cell.place)).or_default().push(cell);
        }
        let of_whole = |side: u16| f64::from(side.max(1));
        levels
            .into_iter()
            .map(|(to, mut cells)| {
                let picture = self.reduced(kept, raster, to, draw, who);
                let across = of_whole(picture.width()) / of_whole(raster.width());
                let down = of_whole(picture.height()) / of_whole(raster.height());
                if across != 1.0 || down != 1.0 {
                    for cell in &mut cells {
                        cell.part = Affine::scale_non_uniform(across, down).transform_rect_bbox(cell.part);
                        cell.place *= Affine::scale_non_uniform(1.0 / across, 1.0 / down);
                    }
                }
                (picture, cells)
            })
            .collect()
    }
}
