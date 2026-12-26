//! The shading of a path-gradient brush of any shape: a small picture of its colours, made once for the brush and cut to each path it fills.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_metafile as mf;
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};
use vello_cpu::Pixmap;

use super::{Drawing, MetaPicture, NotDrawn, bez_of};
use crate::frames::frame::Frame;
use crate::painting::picture::{Decoded, pixmap_of};
use crate::painting::target::{Refused, Target};

/// The most pixels along a side of the picture, and the fewest.
const MOST_PIXELS: f64 = 256.0;
const FEWEST_PIXELS: f64 = 16.0;
/// The pixels of the picture to one of the metafile's: a picture seen four times its size is as fine as the screen.
const PIXELS_TO_ONE: f64 = 4.0;
/// How far the picture reaches past what it fills, on each side, as a share of it. The edge of the fill is the path's own, so the picture's edge
/// may not lie on it: a fill of eight pixels or more has one to spare.
const MARGIN: f64 = 0.125;
/// The most looks at an edge of the boundary that one picture takes, one for each of its pixels and edges: fewer pixels are made past it.
const MOST_LOOKS: f64 = 4_194_304.0;
/// The looks at an edge that cost what decoding a pixel does.
const LOOKS_A_PIXEL: u64 = 4;
/// The most pixels the shadings of one metafile may take in a file that writes a picture out for each draw of it (an EMF, which holds 16 million).
const MOST_WRITTEN: u64 = 2_000_000;

/// The colours of a boundary as pixels.
pub(super) struct Shading {
    pub(super) pixmap: Arc<Pixmap>,
    /// The way from its pixels to the brush's space.
    place: Affine,
}

/// A shading to be made: of what, over which part of the brush's space, and in how many pixels.
pub(super) struct Shade {
    boundary: Arc<mf::Boundary>,
    area: Rect,
    pub(super) size: (u32, u32),
    /// How many paths are filled with it.
    fills: u64,
}

impl Shade {
    /// The shadings the fills of `pic` need, in the order it first draws with them: one for each boundary, over all that is filled with it.
    pub(super) fn all_of(pic: &mf::Picture) -> Vec<Shade> {
        let mut out: Vec<(Shade, f64, f64)> = Vec::new();
        let mut known: HashMap<usize, usize> = HashMap::new();
        for item in &pic.items {
            let mf::Drawn::Path(path) = &item.drawn else { continue };
            let Some(mf::Paint::Boundary(paint)) = path.fill.as_ref().map(|f| &f.paint) else { continue };
            let at = *known.entry(key_of(&paint.boundary)).or_insert_with(|| {
                let shade = Shade { boundary: Arc::clone(&paint.boundary), area: box_of(&paint.boundary), size: (0, 0), fills: 0 };
                out.push((shade, 0.0, 0.0));
                out.len() - 1
            });
            let Some((shade, across, down)) = out.get_mut(at) else { continue };
            let filled = Affine::new(paint.basis).inverse().transform_rect_bbox(bez_of(&path.path).control_box());
            if [filled.x0, filled.y0, filled.x1, filled.y1].iter().all(|v| v.is_finite()) {
                shade.area = shade.area.union(filled);
            }
            shade.fills += 1;
            let [a, b, c, d, ..] = paint.basis;
            (*across, *down) = (across.max(a.hypot(b)), down.max(c.hypot(d)));
        }
        out.into_iter().map(|(shade, across, down)| shade.sized(across, down)).collect()
    }

    /// With the margin, and the pixels for a brush's space whose units are at most `across` and `down` pixels of the metafile.
    fn sized(mut self, across: f64, down: f64) -> Shade {
        self.area = self.area.inflate(self.area.width() * MARGIN, self.area.height() * MARGIN);
        let (wide, high) = (self.area.width() * across, self.area.height() * down);
        let longer = wide.max(high);
        let most = (longer * PIXELS_TO_ONE).clamp(FEWEST_PIXELS, MOST_PIXELS);
        let edges = f64::from(u32::try_from(self.boundary.points.len()).unwrap_or(u32::MAX)).max(1.0);
        let looks = most * most * (wide.min(high) / longer) * edges;
        let fewer = (MOST_LOOKS / looks).sqrt().min(1.0);
        // A size that is no number is the fewest pixels; the two bounds hold the cast.
        let pixels = |side: f64| {
            let size = (side / longer * most * fewer).round();
            (if size > FEWEST_PIXELS { size.min(MOST_PIXELS) } else { FEWEST_PIXELS }) as u32
        };
        self.size = (pixels(wide), pixels(high));
        self
    }

    pub(super) fn key(&self) -> usize {
        key_of(&self.boundary)
    }

    /// The pixels of a file that writes it out for each path it fills.
    pub(super) fn written(&self) -> u64 {
        (u64::from(self.size.0) * u64::from(self.size.1)).saturating_mul(self.fills)
    }

    /// What making it costs, in pixels decoded.
    pub(super) fn effort(&self) -> u64 {
        let pixels = u64::from(self.size.0) * u64::from(self.size.1);
        pixels.saturating_mul(1 + self.boundary.points.len() as u64 / LOOKS_A_PIXEL)
    }

    pub(super) fn make(&self) -> Result<Shading, NotDrawn> {
        let (width, height) = self.size;
        let (across, down) = (self.area.width() / f64::from(width), self.area.height() / f64::from(height));
        let mut rgba: Vec<u8> = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height {
            for x in 0..width {
                let at = [self.area.x0 + (f64::from(x) + 0.5) * across, self.area.y0 + (f64::from(y) + 0.5) * down];
                rgba.extend(self.boundary.colour_at(at));
            }
        }
        match pixmap_of(width, height, &rgba) {
            Decoded::Raster(pixmap) => {
                Ok(Shading { pixmap, place: Affine::translate(self.area.origin().to_vec2()) * Affine::scale_non_uniform(across, down) })
            }
            _ => Err(NotDrawn::Undecodable("the shading of a path gradient".to_owned())),
        }
    }
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Fills `paper`, the path of `fill` on paper, with the shading of a path gradient. False when the caller is to fill it: the paint is another, or
    /// its shading is not made, which is noted, and the ellipse nearest to it stands in. A clip goes by the odd-crossings rule: the reader gives such a
    /// fill that rule, or one figure.
    pub(super) fn meta_shading(
        &mut self,
        fill: &mf::Fill,
        paper: &BezPath,
        (meta, to_paper): (&MetaPicture, Affine),
        drawing: &mut Drawing,
        who: &dyn Fn() -> String,
    ) -> bool {
        let mf::Paint::Boundary(paint) = &fill.paint else { return false };
        if meta.written > MOST_WRITTEN && !self.canvas.shares_images() {
            drawing
                .report
                .note(mf::Detail::CapReached, || "path gradients drawn as radial ones: their shadings would make the file too large".to_owned());
            return false;
        }
        let shading = match meta.shadings.get(&key_of(&paint.boundary)) {
            Some(Ok(shading)) => shading,
            Some(Err(NotDrawn::Undecodable(why) | NotDrawn::Cap(why))) => {
                drawing.report.note(mf::Detail::CapReached, || format!("a path gradient drawn as a radial one: {why}"));
                return false;
            }
            None => {
                drawing.report.note(mf::Detail::CapReached, || "a path gradient whose shading is made over the next frames".to_owned());
                return false;
            }
        };
        let place = to_paper * Affine::new(paint.basis) * shading.place;
        let (width, height) = (f64::from(shading.pixmap.width()), f64::from(shading.pixmap.height()));
        let corners = place * Rect::new(0.0, 0.0, width, height).to_path(0.1);
        if self.canvas.check(&corners, 0.0).is_err() {
            drawing
                .report
                .note(mf::Detail::CapReached, || "a path gradient too large on the screen for its shading, drawn as a radial one".to_owned());
            return false;
        }
        match self.canvas.bring_in(paper.clone(), false, 0.0) {
            Ok(Some((cut, _))) => {
                // Drawing it is work, by the pixels it covers.
                if self.charge(self.image_work(width, height, place), who) {
                    self.canvas.push_clip(&cut);
                    self.canvas.image(&shading.pixmap, place);
                    self.canvas.pop_clip();
                }
            }
            Ok(None) => {}
            Err(Refused::OutOfRange) => drawing.out_of_range += 1,
        }
        true
    }
}

/// What a boundary's shading is kept by: items filled by one brush share the boundary.
fn key_of(boundary: &Arc<mf::Boundary>) -> usize {
    Arc::as_ptr(boundary) as usize
}

/// The box of the points of a boundary, which all are numbers.
fn box_of(boundary: &mf::Boundary) -> Rect {
    let [x, y] = boundary.nearest.center;
    boundary.points.iter().fold(Rect::new(x, y, x, y), |r, p| r.union_pt(Point::new(p[0], p[1])))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/picture/metafile/shading/tests.rs"]
mod tests;
