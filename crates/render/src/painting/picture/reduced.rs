//! The pixels a picture is painted from where it is shown smaller than them: made smaller (`halving.rs`) before they are painted, and only for a target of
//! pixels.

use std::sync::Arc;

use diacraft_doc::Media;
use kurbo::Affine;
use vello_cpu::Pixmap;

use crate::frames::frame::Frame;
use crate::frames::limits::PIXELS_PER_WORK;
use crate::painting::target::Target;

use super::halving::{pixels_read, shrunk_from, steps};

/// A picture of pixels and where among the kept pictures its smaller copies go: with the part and the opacity it was faded to.
#[derive(Clone, Copy)]
pub(super) struct Kept<'a> {
    pub media: &'a Arc<Media>,
    pub opacity: u8,
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// How many steps of the square root of two `pixmap`, painted through `place` (its pixels to paper), goes down each way for this target: none for one that
    /// writes the picture itself.
    pub(super) fn steps_of(&self, pixmap: &Pixmap, place: Affine) -> (u8, u8) {
        if !self.canvas.paints_pixels() {
            return (0, 0);
        }
        steps(self.canvas.to_px() * place, pixmap.width(), pixmap.height())
    }

    /// `pixmap`, the pixels of the picture `kept`, gone down `to` steps each way: kept from before, or made now, by the pixels it reads. A smaller copy that
    /// the work left cannot pay for beside `draw`, the work of painting the picture, is not made: the picture is painted from all its pixels, as without one.
    pub(super) fn reduced(&mut self, kept: Kept<'_>, pixmap: &Arc<Pixmap>, to: (u8, u8), draw: u64, who: &dyn Fn() -> String) -> Arc<Pixmap> {
        if to == (0, 0) {
            return Arc::clone(pixmap);
        }
        let key = (Arc::as_ptr(kept.media) as usize, kept.opacity);
        let (at, from) = self.caches.pictures.halving_on_the_way(key, pixmap, to).unwrap_or_else(|| ((0, 0), Arc::clone(pixmap)));
        if at == to {
            return from;
        }
        let units = pixels_read(from.width(), from.height(), at, to).div_ceil(PIXELS_PER_WORK);
        if units.saturating_add(draw) > self.work_left() || !self.charge(units, who) {
            return Arc::clone(pixmap);
        }
        let Some(made) = shrunk_from(&from, at, to) else { return Arc::clone(pixmap) };
        let made = Arc::new(made);
        self.caches.pictures.keep_halving(key, pixmap, to, &made);
        made
    }
}
