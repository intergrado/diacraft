//! What stands for a StarView metafile in a file that holds none: an EMF where the file takes one, else a PNG, each
//! drawn from a drawing of the one picture.

use std::sync::Arc;
use std::time::Duration;

use diacraft_doc::standin::Original;
use diacraft_doc::{Document, Media};
use diacraft_emf::{EmfArea, EmfOptions};
use diacraft_render::export::{export_limits, unpremultiply};
use diacraft_render::{Limits, Renderer, View};
use kurbo::Affine;

use super::{Budget, Wanted, drawn_in_part, encode};

/// The pixels to an inch of a frame's size in pixels.
const PIXELS_PER_INCH: f64 = 96.0;
/// The longer side of a PNG made at the picture's own size.
const MOST_SIDE: f64 = 2048.0;

/// A drawing of one page that holds `media` alone, in a box of `width` by `height` inches from the origin, and the page.
fn alone(media: &Arc<Media>, width: f64, height: f64) -> Option<(Document, u32)> {
    let mut doc = Document::new_blank();
    let page = doc.pages.iter().next()?.id;
    let shape = crate::stencil::picture_shape(1, (width / 2.0, height / 2.0), (width, height), "EnhMetaFile", Arc::clone(media));
    crate::draw::page_mut(&mut doc, page)?.push_shape(Arc::new(shape));
    Some((doc, page))
}

/// A renderer that draws within `frame` on no paper.
fn renderer(frame: Duration) -> (Renderer, Limits) {
    let limits = Limits { frame_time: Some(frame), text_time: Some(frame), label_time: Some(frame), ..export_limits() };
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_limits(limits);
    renderer.set_paper(None);
    (renderer, limits)
}

/// The EMF of the metafile in `media` in a frame of `width` by `height` pixels.
pub(super) fn emf(media: &Arc<Media>, (width, height): (u32, u32), frame: Duration) -> Result<Vec<u8>, String> {
    let (w, h) = (f64::from(width) / PIXELS_PER_INCH, f64::from(height) / PIXELS_PER_INCH);
    let (doc, page) = alone(media, w, h).ok_or_else(|| "a picture with no page".to_owned())?;
    let (mut renderer, limits) = renderer(frame);
    let options = EmfOptions { paper: None, ..EmfOptions::default() };
    let area = EmfArea { left: 0.0, bottom: 0.0, right: w, top: h };
    let made = diacraft_emf::export_area(&mut renderer, &doc, page, &area, &options, limits).map_err(|why| why.to_string())?;
    if drawn_in_part(&made.skipped) {
        return Err("the picture could not be drawn".to_owned());
    }
    Ok(made.bytes)
}

/// The PNG of the metafile in `media` at the picture's own size, its longer side at most [`MOST_SIDE`] pixels, and that size, for a file
/// that holds bitmaps alone. `None` for bytes that are no metafile that reads, and past `budget`.
pub(crate) fn png(media: &Media, budget: &mut Budget) -> Option<(Vec<u8>, (u32, u32))> {
    let picture = diacraft_metafile::reads_svm(&media.bytes).then(|| diacraft_metafile::parse(&media.bytes).ok())??;
    let longer = picture.width.max(picture.height);
    if !(longer.is_finite() && longer > 0.0) {
        return None;
    }
    let shrink = (MOST_SIDE / longer).min(1.0);
    // Within 1 to 2048 by the clamp.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 1 to 2048")]
    let side = |side: f64| (side * shrink).round().clamp(1.0, MOST_SIDE) as u32;
    let (width, height) = (side(picture.width), side(picture.height));
    let (w, h) = (f64::from(width) / PIXELS_PER_INCH, f64::from(height) / PIXELS_PER_INCH);
    let wanted = Wanted { media: Arc::new(media.clone()), kind: Original::Undrawn, size: (width, height), first: String::new(), more: 0 };
    if !budget.admit(&wanted) {
        return None;
    }
    let (doc, page) = alone(&wanted.media, w, h)?;
    let (mut renderer, _) = renderer(budget.frame());
    let view = View { to_px: Affine::new([PIXELS_PER_INCH, 0.0, 0.0, -PIXELS_PER_INCH, 0.0, f64::from(height)]), width, height };
    let rendered = renderer.render(&doc, page, &view);
    if drawn_in_part(&rendered.skipped) || rendered.width != width || rendered.height != height {
        return None;
    }
    let png = encode(width, height, &unpremultiply(&rendered.rgba_premul)).ok()?;
    Some((png, (width, height)))
}
