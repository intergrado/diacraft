//! A picture of the EMF as a WMF holds it: upright, opaque, 24 bits, rows from the bottom. A picture that stands upright, lies in the part and
//! is cut by nothing but rectangles keeps its own pixels. Any other is drawn by the rasteriser over the paper, upright, at its own pixels'
//! density or 96 to the inch, whichever is more.
//!
//! The DIB's header is adapted from `write/dib.rs` of the metafile crate of craft-libs (MIT OR Apache-2.0; see `NOTICE` and `docs/provenance.md`).

use std::sync::Arc;

use diacraft_metafile::{BitmapItem, Cap, Image, Join, Paint, PathItem};
use diacraft_render::export::ExportError;
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};
use vello_cpu::peniko::{self, Fill};
use vello_cpu::{ImageSource, PaintType, Pixmap, RasterizerSettings, RenderContext, RenderSettings, Resources, TargetInit};

use super::clip::rectangle;
use super::units::Units;
use crate::limits::{MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE};
use crate::num::over_channel;

/// How far apart two coordinates may be and still be one, in units.
const SAME: f64 = 0.01;

/// The most paths a waiting scene holds before the ground renders what waits and starts again. A wait of 100,000 simple paths holds their
/// elements and the rasteriser's copy, some tens of megabytes; this keeps the wait to a few.
const MAX_WAITING_PATHS: usize = 65_536;

/// A see-through fill the EMF lays over a picture: its colour, where it lies and what cuts it, in units.
pub(super) struct Tint {
    pub(super) color: [u8; 4],
    pub(super) area: BezPath,
    pub(super) clip: Vec<(BezPath, bool)>,
}

/// A picture ready for its record: where it goes, in units, its size in pixels and its DIB.
#[derive(Debug)]
pub(super) struct Placed {
    pub(super) dest: Rect,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) dib: Vec<u8>,
}

/// The pixels a picture shows: straight RGBA, rows from the top.
struct Source {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

/// What the items before a picture draw on the part, in pixels at 96 to the inch or as many as the limits of a picture allow, the paper first.
pub(super) struct Ground {
    canvas: Pixmap,
    to_px: Affine,
    ctx: RenderContext,
    resources: Resources,
    waiting: usize,
}

impl Ground {
    /// A ground of `units` over `paper`, held to the limits of a picture.
    pub(super) fn new(units: Units, paper: [u8; 3]) -> Ground {
        let part = units.part();
        let (width, height) = canvas_size(part, 1.0 / units.per_pixel);
        let mut canvas = Pixmap::new(width, height);
        fill_paper(&mut canvas, paper);
        let to_px = Affine::scale_non_uniform(f64::from(width) / part.width(), f64::from(height) / part.height());
        let ctx = RenderContext::new_with(width, height, RenderSettings { num_threads: 0, ..RenderSettings::default() });
        Ground { canvas, to_px, ctx, resources: Resources::new(), waiting: 0 }
    }

    /// The colour at `at`, in units, of the nearest pixel of the ground.
    fn colour(&self, at: Point) -> [u8; 3] {
        let (width, height) = (self.canvas.width(), self.canvas.height());
        let p = self.to_px * at;
        let x = edge(p.x, width.saturating_sub(1));
        let y = edge(p.y, height.saturating_sub(1));
        let data = self.canvas.data_as_u8_slice();
        let at = (usize::from(y) * usize::from(width) + usize::from(x)) * 4;
        [data[at], data[at + 1], data[at + 2]]
    }

    /// Fills `canvas` with the ground, `to_canvas` taking its pixels to units.
    fn under(&self, canvas: &mut Pixmap, to_canvas: Affine) {
        let to_units = to_canvas.inverse();
        let (width, height) = (canvas.width(), canvas.height());
        let data = canvas.data_as_u8_slice_mut();
        for y in 0..height {
            for x in 0..width {
                let at = to_units * Point::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
                let [r, g, b] = self.colour(at);
                let i = (usize::from(y) * usize::from(width) + usize::from(x)) * 4;
                data[i..i + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
        canvas.set_may_have_transparency(false);
    }

    /// Adds the fill and the line of `item`, cut by `clip`, to the scene that waits for the ground.
    pub(super) fn path(&mut self, item: &PathItem, path: &BezPath, clip: &[(BezPath, bool)], units: Units) -> Result<(), ExportError> {
        if path.elements().is_empty() {
            return Ok(());
        }
        push_clips(&mut self.ctx, self.to_px, clip);
        if let Some(fill) = &item.fill
            && let &Paint::Solid([r, g, b, a]) = &fill.paint
        {
            self.ctx.set_paint(peniko::Color::from_rgba8(r, g, b, a));
            self.ctx.set_fill_rule(if fill.even_odd { Fill::EvenOdd } else { Fill::NonZero });
            self.ctx.fill_path(path);
        }
        if let Some(stroke) = &item.stroke
            && let &Paint::Solid([r, g, b, a]) = &stroke.paint
        {
            let cap = match stroke.cap {
                Cap::Butt => kurbo::Cap::Butt,
                Cap::Round => kurbo::Cap::Round,
                Cap::Square => kurbo::Cap::Square,
            };
            let join = match stroke.join {
                Join::Miter => kurbo::Join::Miter,
                Join::Round => kurbo::Join::Round,
                Join::Bevel => kurbo::Join::Bevel,
            };
            let pen = kurbo::Stroke::new(stroke.width * units.per_pixel).with_caps(cap).with_join(join).with_miter_limit(stroke.miter_limit);
            self.ctx.set_paint(peniko::Color::from_rgba8(r, g, b, a));
            self.ctx.set_stroke(pen);
            self.ctx.stroke_path(path);
        }
        clip.iter().for_each(|_| self.ctx.pop_clip());
        self.waiting = self.waiting.saturating_add(1);
        if self.waiting > MAX_WAITING_PATHS {
            self.render();
        }
        Ok(())
    }

    /// Renders the paths that wait into the canvas, once, and starts a new scene.
    pub(super) fn render(&mut self) {
        if self.waiting == 0 {
            return;
        }
        self.ctx.flush();
        self.ctx.render_with(
            &mut self.canvas,
            &mut self.resources,
            RasterizerSettings { target_init: TargetInit::SrcOver, ..RasterizerSettings::default() },
        );
        self.ctx.reset();
        self.waiting = 0;
        crate::work::ground_render();
    }

    /// Draws the placed picture `placed` into the ground, cut to `clip` when a rectangle cuts it.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "the box and the picture's pixels are held within 16 bits first"
    )]
    pub(super) fn picture(&mut self, placed: &Placed, clip: Option<Rect>) {
        let dest = clip.map_or(placed.dest, |r| placed.dest.intersect(r));
        if dest.width() <= 0.0 || dest.height() <= 0.0 {
            return;
        }
        self.render();
        let [sx, _, _, sy, _, _] = self.to_px.as_coeffs();
        let a = self.to_px * Point::new(dest.x0, dest.y0);
        let b = self.to_px * Point::new(dest.x1, dest.y1);
        let (x0, x1) = (edge(a.x, self.canvas.width()), edge(b.x, self.canvas.width()));
        let (y0, y1) = (edge(a.y, self.canvas.height()), edge(b.y, self.canvas.height()));
        let stride = (placed.width as usize * 3).div_ceil(4) * 4;
        let (gw, pw, ph) = (usize::from(self.canvas.width()), placed.width as usize, placed.height as usize);
        let data = self.canvas.data_as_u8_slice_mut();
        // The pixels lie in the picture's whole box, also where a rectangle shows a part of it.
        let whole = placed.dest;
        for y in y0..y1 {
            let row = (((f64::from(y) + 0.5) / sy - whole.y0) / whole.height() * ph as f64).floor().clamp(0.0, ph.saturating_sub(1) as f64);
            let stored = (ph - 1 - row as usize) * stride;
            for x in x0..x1 {
                let column = (((f64::from(x) + 0.5) / sx - whole.x0) / whole.width() * pw as f64).floor().clamp(0.0, pw.saturating_sub(1) as f64);
                let at = 40 + stored + column as usize * 3;
                let i = (usize::from(y) * gw + usize::from(x)) * 4;
                data[i..i + 4].copy_from_slice(&[placed.dib[at + 2], placed.dib[at + 1], placed.dib[at], 255]);
            }
        }
    }
}

/// `v`, a ground coordinate, held to its pixels.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the coordinate is clamped to the ground's pixels first")]
fn edge(v: f64, most: u16) -> u16 {
    v.floor().clamp(0.0, f64::from(most)) as u16
}

/// Fills `canvas` with the opaque `paper`.
fn fill_paper(canvas: &mut Pixmap, paper: [u8; 3]) {
    for px in canvas.data_as_u8_slice_mut().as_chunks_mut::<4>().0 {
        *px = [paper[0], paper[1], paper[2], 255];
    }
    canvas.set_may_have_transparency(false);
}

/// The box of `item` when it looks at the ground: it is turned, cut by an outline, or has a pixel that is not opaque.
pub(super) fn look_box(item: &BitmapItem, outline: bool, units: Units) -> Option<Rect> {
    let [ul, ur, ll] = item.quad.map(|q| units.point(q));
    if !ul.is_finite() || !ur.is_finite() || !ll.is_finite() {
        return None;
    }
    let upright = (ul.y - ur.y).abs() <= SAME && (ul.x - ll.x).abs() <= SAME;
    if upright && !outline && !see_through(item) {
        return None;
    }
    Some(Rect::from_points(ul, ur).union_pt(ll).union_pt(ur + (ll - ul)))
}

/// Whether `item` has a pixel that is not opaque.
fn see_through(item: &BitmapItem) -> bool {
    let Image::Rgba { data, .. } = &item.image else {
        return false;
    };
    data.as_chunks::<4>().0.iter().any(|[_, _, _, a]| *a < 255)
}

/// The colour of `item` when it is the one see-through pixel the EMF lays over a picture.
pub(super) fn tint_color(item: &BitmapItem) -> Option<[u8; 4]> {
    match &item.image {
        Image::Rgba { width: 1, height: 1, data } => {
            let pixel: [u8; 4] = data.get(..4)?.try_into().ok()?;
            (pixel[3] < 255).then_some(pixel)
        }
        _ => None,
    }
}

/// The picture `item` over `ground`, or over `paper` when there is none, cut by `clip` and mixed with the `tints` that lie over it; `None` when nothing of it shows.
pub(super) fn place_with(
    item: &BitmapItem,
    units: Units,
    clip: &[(BezPath, bool)],
    tints: &[&Tint],
    paper: [u8; 3],
    ground: Option<&Ground>,
) -> Result<Option<Placed>, ExportError> {
    let Some(source) = source_of(item)? else {
        return Ok(None);
    };
    let corners @ [ul, ur, ll] = item.quad.map(|q| units.point(q));
    if !corners.iter().all(|p| p.is_finite()) {
        return Ok(None);
    }
    let dest = Rect::from_points(ul, Point::new(ur.x, ll.y));
    let upright = (ul.y - ur.y).abs() <= SAME && (ul.x - ll.x).abs() <= SAME;
    let boxes: Option<Vec<Rect>> = clip.iter().map(|(path, _)| rectangle(path)).collect();
    match boxes {
        Some(boxes) if upright && tints.is_empty() && units.holds(dest) => {
            // The records cut it to the rectangles; one wholly outside them shows nothing.
            if boxes.iter().fold(dest, |shows, r| shows.intersect(*r)).area() <= 0.0 {
                return Ok(None);
            }
            kept(&source, dest, ur.x < ul.x, ll.y < ul.y, paper, ground)
        }
        _ => drawn(source, corners, units, clip, tints, paper, ground),
    }
}

/// The source rectangle of the picture's pixels.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "each edge is clamped to the picture's size first")]
fn source_of(item: &BitmapItem) -> Result<Option<Source>, ExportError> {
    let broken = || ExportError::Bug("a picture of the EMF is not in pixels".to_owned());
    let Image::Rgba { width, height, data } = &item.image else {
        return Err(broken());
    };
    let [x, y, w, h] = item.src.unwrap_or([0.0, 0.0, f64::from(*width), f64::from(*height)]);
    let edge = |v: f64, most: u32| v.round().clamp(0.0, f64::from(most)) as u32;
    let (left, top, right, bottom) = (edge(x, *width), edge(y, *height), edge(x + w, *width), edge(y + h, *height));
    if left >= right || top >= bottom {
        return Ok(None);
    }
    if right - left > MAX_PICTURE_SIDE || bottom - top > MAX_PICTURE_SIDE {
        return Err(ExportError::TooLarge("a picture in the part is too large for a WMF".to_owned()));
    }
    let mut rgba = Vec::new();
    for row in top..bottom {
        let from = (row as usize * *width as usize + left as usize) * 4;
        rgba.extend_from_slice(data.get(from..from + (right - left) as usize * 4).ok_or_else(broken)?);
    }
    Ok(Some(Source { width: right - left, height: bottom - top, rgba }))
}

/// The picture's own pixels over the paper or the ground, turned left to right or top to bottom where its corners say.
fn kept(source: &Source, dest: Rect, mirrored: bool, flipped: bool, paper: [u8; 3], ground: Option<&Ground>) -> Result<Option<Placed>, ExportError> {
    if dest.width() <= 0.0 || dest.height() <= 0.0 {
        return Ok(None);
    }
    let (w, h) = (source.width as usize, source.height as usize);
    let pixels = source.rgba.as_chunks::<4>().0;
    let clear = ground.is_some() && pixels.iter().any(|p| p[3] < 255);
    let (dx, dy) = (dest.width() / f64::from(source.width), dest.height() / f64::from(source.height));
    let mut at_y = dest.y0 + 0.5 * dy;
    let mut rgb = Vec::with_capacity(pixels.len() * 3);
    for row in 0..h {
        let y = if flipped { h - 1 - row } else { row };
        let mut at_x = dest.x0 + 0.5 * dx;
        for column in 0..w {
            let x = if mirrored { w - 1 - column } else { column };
            let [r, g, b, a] = pixels.get(y * w + x).copied().unwrap_or_default();
            let under = if clear && a < 255 { ground.map_or(paper, |g| g.colour(Point::new(at_x, at_y))) } else { paper };
            rgb.extend([over_channel(r, a, under[0]), over_channel(g, a, under[1]), over_channel(b, a, under[2])]);
            at_x += dx;
        }
        at_y += dy;
    }
    placed(dest, source.width, source.height, &rgb)
}

/// The picture drawn upright over the paper or the ground, in the box of what of it shows within the part.
fn drawn(
    source: Source,
    [ul, ur, ll]: [Point; 3],
    units: Units,
    clip: &[(BezPath, bool)],
    tints: &[&Tint],
    paper: [u8; 3],
    ground: Option<&Ground>,
) -> Result<Option<Placed>, ExportError> {
    let mut area = Rect::from_points(ul, ur).union_pt(ll).union_pt(ur + (ll - ul));
    for (path, _) in clip {
        area = area.intersect(path.bounding_box());
    }
    area = area.intersect(units.part());
    if area.width() < 1.0 || area.height() < 1.0 {
        return Ok(None);
    }
    // Pixels to a unit: the picture's own, or 96 to the inch.
    let own = (f64::from(source.width) / ul.distance(ur).max(1.0)).max(f64::from(source.height) / ul.distance(ll).max(1.0));
    let (width, height) = canvas_size(area, own.max(1.0 / units.per_pixel));
    let to_canvas =
        Affine::scale_non_uniform(f64::from(width) / area.width(), f64::from(height) / area.height()) * Affine::translate(-area.origin().to_vec2());

    let mut ctx = RenderContext::new_with(width, height, RenderSettings { num_threads: 0, ..RenderSettings::default() });
    push_clips(&mut ctx, to_canvas, clip);

    // The picture's pixels (0, 0), (width, 0) and (0, height) onto its corners.
    let (iw, ih) = (f64::from(source.width), f64::from(source.height));
    let place = Affine::new([(ur.x - ul.x) / iw, (ur.y - ul.y) / iw, (ll.x - ul.x) / ih, (ll.y - ul.y) / ih, ul.x, ul.y]);
    let image = vello_cpu::Image { image: ImageSource::Pixmap(Arc::new(pixmap(source)?)), sampler: peniko::ImageSampler::default() };
    ctx.set_transform(to_canvas * place);
    ctx.set_paint(PaintType::Image(image));
    ctx.set_fill_rule(Fill::NonZero);
    ctx.fill_rect(&Rect::new(0.0, 0.0, iw, ih));

    for tint in tints {
        push_clips(&mut ctx, to_canvas, &tint.clip);
        let [r, g, b, a] = tint.color;
        ctx.set_transform(to_canvas);
        ctx.set_paint(peniko::Color::from_rgba8(r, g, b, a));
        ctx.set_fill_rule(Fill::NonZero);
        ctx.fill_path(&tint.area);
        tint.clip.iter().for_each(|_| ctx.pop_clip());
    }
    clip.iter().for_each(|_| ctx.pop_clip());

    let mut canvas = Pixmap::new(width, height);
    match ground {
        Some(ground) => ground.under(&mut canvas, to_canvas),
        None => fill_paper(&mut canvas, paper),
    }
    ctx.flush();
    ctx.render_with(&mut canvas, &mut Resources::new(), RasterizerSettings { target_init: TargetInit::SrcOver, ..RasterizerSettings::default() });
    // The paper under all of it is opaque, so every pixel is.
    let rgb: Vec<u8> = canvas.data_as_u8_slice().as_chunks::<4>().0.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
    placed(area, u32::from(width), u32::from(height), &rgb)
}

/// The canvas for `area` units at `density` pixels to a unit, held within the caps of a picture.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "both sides are held within 16,384 first")]
fn canvas_size(area: Rect, density: f64) -> (u16, u16) {
    let (width, height) = ((area.width() * density).ceil().max(1.0), (area.height() * density).ceil().max(1.0));
    let side = f64::from(MAX_PICTURE_SIDE);
    let shrink = (side / width).min(side / height).min((MAX_PICTURE_PIXELS as f64 / (width * height)).sqrt()).min(1.0);
    let whole = |v: f64| (v * shrink).floor().max(1.0) as u16;
    (whole(width), whole(height))
}

fn push_clips(ctx: &mut RenderContext, to_canvas: Affine, clip: &[(BezPath, bool)]) {
    ctx.set_transform(to_canvas);
    for (path, even_odd) in clip {
        ctx.set_fill_rule(if *even_odd { Fill::EvenOdd } else { Fill::NonZero });
        ctx.push_clip_path(path);
    }
}

/// The source as the rasteriser holds pixels: premultiplied.
fn pixmap(source: Source) -> Result<Pixmap, ExportError> {
    let side = |v: u32| u16::try_from(v).map_err(|_| ExportError::Bug("a picture's side past 16 bits".to_owned()));
    let mut out = Pixmap::new(side(source.width)?, side(source.height)?);
    for (to, [r, g, b, a]) in out.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut().zip(source.rgba.as_chunks::<4>().0) {
        *to = [over_channel(*r, *a, 0), over_channel(*g, *a, 0), over_channel(*b, *a, 0), *a];
    }
    out.set_may_have_transparency(true);
    Ok(out)
}

fn placed(dest: Rect, width: u32, height: u32, rgb: &[u8]) -> Result<Option<Placed>, ExportError> {
    let dib = dib24(width, height, rgb).ok_or_else(|| ExportError::Bug("a picture's pixels do not fit its size".to_owned()))?;
    Ok(Some(Placed { dest, width, height, dib }))
}

/// A `BITMAPINFOHEADER` and the pixels of `rgb` (rows from the top) as a bottom-up 24-bit DIB, each row padded to 4 bytes. The header says
/// 2,835 pixels to the metre; the record gives the size on the page.
pub(super) fn dib24(width: u32, height: u32, rgb: &[u8]) -> Option<Vec<u8>> {
    let row = usize::try_from(width).ok()?.checked_mul(3)?;
    let stride = row.checked_next_multiple_of(4)?;
    let size = stride.checked_mul(usize::try_from(height).ok()?)?;
    if rgb.len() != row.checked_mul(usize::try_from(height).ok()?)? {
        return None;
    }
    let mut out = Vec::with_capacity(size.checked_add(40)?);
    // The header's 40 bytes, the size in pixels (positive: bottom-up), one plane of 24 bits.
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&i32::try_from(width).ok()?.to_le_bytes());
    out.extend_from_slice(&i32::try_from(height).ok()?.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    // No compression, the bytes of the pixels, the density and no palette.
    for v in [0, u32::try_from(size).ok()?, 2835, 2835, 0, 0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for line in rgb.chunks_exact(row.max(1)).rev() {
        let start = out.len();
        out.extend(line.as_chunks::<3>().0.iter().flat_map(|[r, g, b]| [*b, *g, *r]));
        out.resize(start + stride, 0);
    }
    Some(out)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/wmf/bitmap/tests.rs"]
mod tests;
