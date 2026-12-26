//! The pixels of a part of a page, drawn at the size a picture of it takes: for a raster export of the page, of the box of its shapes or
//! of a selection. Drawn at that size, never made smaller or larger from another picture.

use diacraft_color::Rgba;
use diacraft_doc::Document;
use kurbo::{Affine, Rect};

use super::{ExportError, export_limits, unpremultiply};
use crate::frames::limits::{MAX_VIEW_PIXELS, MAX_VIEW_SIDE};
use crate::frames::skips::{SkipKind, Skipped};
use crate::{PageId, Rendered, Renderer, View};

/// What of a page is drawn, and where in the picture.
#[derive(Clone, Copy, Debug)]
pub struct AreaRequest {
    /// The part, in paper inches from the page's lower-left corner.
    pub part: Rect,
    /// The picture's width and height in pixels.
    pub canvas: (u32, u32),
    /// The box of the picture the part fills: left, top, width and height in pixels, inside the canvas.
    pub drawing: (u32, u32, u32, u32),
    /// The colour of the paper, over the whole picture; `None` leaves it transparent where nothing is drawn.
    pub paper: Option<Rgba>,
}

/// The pixels of a part of a page.
#[derive(Clone, Debug)]
pub struct AreaPixels {
    /// Straight (not premultiplied) RGBA8, row by row from the top, `canvas.0 * canvas.1 * 4` bytes.
    pub rgba: Vec<u8>,
    /// What was left out or drawn by a stand-in, as [`Exported::skipped`](super::Exported::skipped) says it.
    pub skipped: Vec<Skipped>,
}

/// Draws `request.part` of `page` into `request.drawing` of a picture of `request.canvas` pixels, within the limits of an export. Thin
/// strokes keep their paper coordinates, as [`export_png`](super::export_png) draws them. The renderer's limits, paper and snapping are
/// put back.
///
/// # Errors
///
/// No such page, a part, a picture or a box of no size or past what is drawn, or a bug in drawing.
pub fn area_pixels(renderer: &mut Renderer, doc: &Document, page: PageId, request: &AreaRequest) -> Result<AreaPixels, ExportError> {
    if doc.page(page).is_none() {
        return Err(ExportError::NoSuchPage(page));
    }
    let view = view_of(request)?;
    let (kept_limits, kept_paper, kept_box) = (renderer.limits(), renderer.paper(), renderer.paper_box);
    let kept_snap = std::mem::replace(&mut renderer.snap_strokes, false);
    renderer.set_limits(export_limits());
    renderer.set_paper(request.paper);
    renderer.set_paper_box(Some(request.part));
    let rendered = renderer.render(doc, page, &view);
    renderer.set_limits(kept_limits);
    renderer.set_paper(kept_paper);
    renderer.set_paper_box(kept_box);
    renderer.snap_strokes = kept_snap;
    if let Some(bug) = rendered.skipped.iter().find(|s| s.kind == SkipKind::Recovered) {
        return Err(ExportError::Bug(bug.first.clone()));
    }
    if rendered.count(SkipKind::ViewRefused) > 0 {
        return Err(ExportError::TooLarge(format!("{} by {} pixels", view.width, view.height)));
    }
    Ok(AreaPixels { rgba: composed(request, &rendered), skipped: rendered.skipped })
}

/// The view that takes the part onto the box, with the picture's sizes within what the renderer draws.
fn view_of(request: &AreaRequest) -> Result<View, ExportError> {
    let (canvas, (x, y, width, height), part) = (request.canvas, request.drawing, request.part);
    let inside = u64::from(x) + u64::from(width) <= u64::from(canvas.0) && u64::from(y) + u64::from(height) <= u64::from(canvas.1);
    let sized = part.width().is_finite() && part.height().is_finite() && part.width() > 0.0 && part.height() > 0.0;
    if !(sized && width > 0 && height > 0 && inside) {
        return Err(ExportError::Encode("the part has no size, or does not fit the picture".to_owned()));
    }
    let pixels = u64::from(canvas.0) * u64::from(canvas.1);
    if canvas.0 > MAX_VIEW_SIDE || canvas.1 > MAX_VIEW_SIDE || pixels > MAX_VIEW_PIXELS {
        let what = format!("{} by {} pixels is past {MAX_VIEW_SIDE} a side or {MAX_VIEW_PIXELS} pixels", canvas.0, canvas.1);
        return Err(ExportError::TooLarge(what));
    }
    let (sx, sy) = (f64::from(width) / part.width(), f64::from(height) / part.height());
    let to_px = Affine::new([sx, 0.0, 0.0, -sy, -part.x0 * sx, part.y1 * sy]);
    Ok(View { to_px, width, height })
}

/// The picture: the box's pixels, straight, on a canvas of the paper's colour. The paper is opaque, so a pixel the box covers in part is
/// laid on it.
fn composed(request: &AreaRequest, rendered: &Rendered) -> Vec<u8> {
    let (canvas, (x, y, width, height)) = (request.canvas, request.drawing);
    let paper = request.paper.map_or([0; 4], |c| [c.r, c.g, c.b, 255]);
    let mut premul = rendered.rgba_premul.clone();
    if request.paper.is_some() {
        lay_on(&mut premul, paper);
    }
    let drawn = unpremultiply(&premul);
    let mut rgba = paper.repeat(canvas.0 as usize * canvas.1 as usize);
    let (row, stride) = (width as usize * 4, canvas.0 as usize * 4);
    for line in 0..height as usize {
        let from = drawn.get(line * row..(line + 1) * row);
        let to = rgba.get_mut((y as usize + line) * stride + x as usize * 4..).and_then(|rest| rest.get_mut(..row));
        if let (Some(from), Some(to)) = (from, to) {
            to.copy_from_slice(from);
        }
    }
    rgba
}

/// Lays premultiplied pixels on the opaque colour `paper`: each channel gains the paper's share of what the pixel does not cover.
fn lay_on(premul: &mut [u8], paper: [u8; 4]) {
    for pixel in premul.as_chunks_mut::<4>().0 {
        let rest = 255 - u32::from(pixel[3]);
        for (channel, under) in pixel.iter_mut().zip(paper) {
            let share = (u32::from(under) * rest + 127) / 255;
            *channel = u8::try_from(u32::from(*channel) + share).unwrap_or(u8::MAX);
        }
    }
}
