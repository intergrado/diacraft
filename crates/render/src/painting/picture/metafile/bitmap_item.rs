//! A bitmap of a metafile picture, painted onto its parallelogram.

use std::sync::Arc;

use diacraft_doc::Media;
use diacraft_metafile as mf;
use kurbo::{Affine, BezPath, Point};
use vello_cpu::Pixmap;

use super::{Bitmap, Drawing, MetaPicture, NotDrawn, key_of};
use crate::frames::frame::Frame;
use crate::painting::picture::adjust;
use crate::painting::picture::reduced::Kept;
use crate::painting::target::{Refused, Target};

impl<T: Target> Frame<'_, '_, '_, T> {
    pub(super) fn meta_bitmap(
        &mut self,
        b: &mf::BitmapItem,
        (media, meta): (&Arc<Media>, &MetaPicture),
        to_paper: Affine,
        drawing: &mut Drawing,
        who: &dyn Fn() -> String,
    ) {
        let Some(found) = meta.bitmaps.get(&key_of(&b.image)) else {
            // Not decoded yet: a later frame has it.
            drawing.report.note(mf::Detail::CapReached, || "a bitmap that is decoded over the next frames".to_owned());
            return;
        };
        let bitmap = match found {
            Ok(bitmap) => bitmap,
            Err(NotDrawn::Undecodable(why)) => {
                drawing.report.note(mf::Detail::BitmapUndecodable, || why.clone());
                return;
            }
            Err(NotDrawn::Cap(why)) => {
                drawing.report.note(mf::Detail::CapReached, || why.clone());
                return;
            }
        };
        let (iw, ih) = bitmap.size;
        // The source rectangle in the image's own pixels (all of it when the item names none), onto the parallelogram of three corners.
        let [sx, sy, sw, sh] = b.src.filter(|s| s[2] > 0.0 && s[3] > 0.0 && s.iter().all(|v| v.is_finite())).unwrap_or([0.0, 0.0, iw, ih]);
        let [ul, ur, ll] = b.quad;
        let (a, bb) = ((ur[0] - ul[0]) / sw, (ur[1] - ul[1]) / sw);
        let (c, d) = ((ll[0] - ul[0]) / sh, (ll[1] - ul[1]) / sh);
        let to_frame = Affine::new([a, bb, c, d, ul[0] - (sx * a + sy * c), ul[1] - (sx * bb + sy * d)]);
        // The pixmap may be the image reduced by a whole factor, or halved: its pixel space is scaled up to the image's.
        let place_of = |pixmap: &Pixmap| {
            let (kx, ky) = (iw / f64::from(pixmap.width()).max(1.0), ih / f64::from(pixmap.height()).max(1.0));
            to_paper * to_frame * Affine::scale_non_uniform(kx, ky)
        };
        let place = place_of(&bitmap.pixmap);
        // Nothing outside the parallelogram of the draw is shown: the image has more than the source rectangle.
        let lr = [ur[0] + ll[0] - ul[0], ur[1] + ll[1] - ul[1]];
        let mut quad = BezPath::new();
        for (i, p) in [ul, ur, lr, ll].iter().enumerate() {
            let q = to_paper * Point::new(p[0], p[1]);
            if i == 0 { quad.move_to(q) } else { quad.line_to(q) }
        }
        quad.close_path();
        if !place.as_coeffs().iter().all(|v| v.is_finite()) {
            return;
        }
        match self.canvas.check(&quad, 0.0) {
            Ok(true) => {
                // Drawing the bitmap is work, by the pixels it covers.
                let draw = self.image_work(f64::from(bitmap.pixmap.width()), f64::from(bitmap.pixmap.height()), place);
                let painted = self.meta_pixels(media, bitmap, place, draw, (drawing, who));
                if !self.charge(draw, who) {
                    return;
                }
                self.canvas.push_clip(&quad);
                self.canvas.image(&painted, place_of(&painted));
                self.canvas.pop_clip();
            }
            Ok(false) => {}
            Err(Refused::OutOfRange) => drawing.out_of_range += 1,
        }
    }

    /// The pixels `bitmap` is painted from through `place`: all of them, or a smaller copy where it is shown smaller than its pixels. A metafile takes no
    /// transparency, so its pictures are kept with the metafile whole.
    fn meta_pixels(
        &mut self,
        media: &Arc<Media>,
        bitmap: &Bitmap,
        place: Affine,
        draw: u64,
        (drawing, who): (&mut Drawing, &dyn Fn() -> String),
    ) -> Arc<Pixmap> {
        let to = self.steps_of(&bitmap.pixmap, place);
        let found = (Arc::as_ptr(&bitmap.pixmap) as usize, to);
        if let Some(known) = drawing.halved.get(&found) {
            return Arc::clone(known);
        }
        let painted = self.reduced(Kept { media, opacity: adjust::OPAQUE }, &bitmap.pixmap, to, draw, who);
        drawing.halved.insert(found, Arc::clone(&painted));
        painted
    }
}
