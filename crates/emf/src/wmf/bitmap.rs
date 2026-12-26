//! A picture of the EMF as a WMF holds it: upright, opaque, 24 bits, rows from the bottom. A picture that stands upright, lies in the part and
//! is cut by nothing but rectangles keeps its own pixels. Any other is drawn by the rasteriser over the paper, upright, at its own pixels'
//! density or 96 to the inch, whichever is more.
//!
//! The DIB's header is adapted from `write/dib.rs` of the metafile crate of craft-libs (MIT OR Apache-2.0; see `NOTICE` and `docs/provenance.md`).

use std::sync::Arc;

use diacraft_metafile::{BitmapItem, Image};
use diacraft_render::export::ExportError;
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};
use vello_cpu::peniko::{self, Fill};
use vello_cpu::{ImageSource, PaintType, Pixmap, RenderContext, RenderSettings, Resources};

use super::clip::rectangle;
use super::units::Units;
use crate::limits::{MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE};
use crate::num::over_channel;

/// How far apart two coordinates may be and still be one, in units.
const SAME: f64 = 0.01;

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

/// The picture `item` over `paper`, cut by `clip` and mixed with the `tints` that lie over it; `None` when nothing of it shows.
pub(super) fn place(
    item: &BitmapItem,
    units: Units,
    clip: &[(BezPath, bool)],
    tints: &[&Tint],
    paper: [u8; 3],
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
            kept(&source, dest, ur.x < ul.x, ll.y < ul.y, paper)
        }
        _ => drawn(source, corners, units, clip, tints, paper),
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

/// The picture's own pixels over the paper, turned left to right or top to bottom where its corners say.
fn kept(source: &Source, dest: Rect, mirrored: bool, flipped: bool, paper: [u8; 3]) -> Result<Option<Placed>, ExportError> {
    if dest.width() <= 0.0 || dest.height() <= 0.0 {
        return Ok(None);
    }
    let (w, h) = (source.width as usize, source.height as usize);
    let pixels = source.rgba.as_chunks::<4>().0;
    let mut rgb = Vec::with_capacity(pixels.len() * 3);
    for row in 0..h {
        let y = if flipped { h - 1 - row } else { row };
        for column in 0..w {
            let x = if mirrored { w - 1 - column } else { column };
            let [r, g, b, a] = pixels.get(y * w + x).copied().unwrap_or_default();
            rgb.extend([over_channel(r, a, paper[0]), over_channel(g, a, paper[1]), over_channel(b, a, paper[2])]);
        }
    }
    placed(dest, source.width, source.height, &rgb)
}

/// The picture drawn upright over the paper, in the box of what of it shows within the part.
fn drawn(
    source: Source,
    [ul, ur, ll]: [Point; 3],
    units: Units,
    clip: &[(BezPath, bool)],
    tints: &[&Tint],
    paper: [u8; 3],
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
    ctx.set_paint(peniko::Color::from_rgba8(paper[0], paper[1], paper[2], 255));
    ctx.fill_rect(&Rect::new(0.0, 0.0, f64::from(width), f64::from(height)));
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
    ctx.flush();
    ctx.render(&mut canvas, &mut Resources::new());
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
