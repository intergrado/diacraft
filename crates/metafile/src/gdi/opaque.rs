//! The rectangle of a text record that `ETO_OPAQUE` fills with the background colour.

use super::{ETO_OPAQUE, Gdi};
use crate::canvas::Canvas;
use crate::clip::{self, Clip};
use crate::geom;
use crate::model::{Drawn, Fill, Paint, PathItem};

impl Gdi {
    /// Fills a text record's rectangle (left, top, right, bottom) with the background colour, cut by `clip`, when the options ask for it. It
    /// needs no font, and a record of no characters fills as one of many does: many programs fill a box that way.
    pub(super) fn fill_opaque(&self, cv: &mut Canvas, clip: &Clip, rect: Option<[f64; 4]>, options: u32) {
        let Some(r) = rect.filter(|_| options & ETO_OPAQUE != 0) else { return };
        let ops = geom::transformed(&geom::rect(r[0], r[1], r[2], r[3]), &self.to_frame());
        if let Some(path) = clip::path_of(&ops) {
            let fill = Fill { paint: Paint::Solid(self.dc.bk_color), even_odd: false };
            cv.emit(clip, Drawn::Path(Box::new(PathItem { path, fill: Some(fill), stroke: None })), geom::point_count(&ops));
        }
    }
}
