//! Color as black: every colour of a sheet that is not white drawn as black, for a published file (in `docs/commands/file.md`, **ours**).
//!
//! White (255, 255, 255) stays white and every other colour is black, whatever its lightness; how see-through each is stays. A sheet drawn onto a target
//! ([`crate::output::print::draw_sheet`], the PDF) has its colours turned as they are handed over ([`Blacked`]); a sheet drawn as pixels
//! ([`crate::Renderer::render_sheet`]) is drawn in colour and each pixel turned after, so there the softened edge of a line is black too.

use std::ops::Range;
use std::sync::{Arc, Weak};

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, Rect, Stroke};
use vello_cpu::Pixmap;

use crate::painting::target::{Gradient, GradientStop, ImageCell, Layer, Paint, Refused, ShapeLabel, Target, TextRun};

/// How far inside its end a gradient that is white only at that end changes to black, as a share of its length: the white beyond the end is then a stretch of the
/// gradient, not a single point of it.
const WHITE_END: f64 = 1.0 / 1024.0;

/// A target that hands every colour on to `inner` as black, and white as white. A blur or a layer is then made of black and white paints.
///
/// Everything else is `inner`'s: its units, its size, its clips, its layers and blurs, its text, what it is told of the shapes. **It blurs only where `inner` also draws masked layers**, as
/// [`Grayed`](super::gray::Grayed) does and for its reason.
pub(crate) struct Blacked<'t, T: Target> {
    inner: &'t mut T,
    /// The picture turned last and what it became: a picture drawn many times in a row, as a pattern's tile is, is turned once.
    turned: Option<(Weak<Pixmap>, Arc<Pixmap>)>,
    /// The masks whose ink is being painted, nested ones included: a mask is not a colour to turn.
    masks: usize,
}

impl<'t, T: Target> Blacked<'t, T> {
    pub(crate) fn new(inner: &'t mut T) -> Blacked<'t, T> {
        Blacked { inner, turned: None, masks: 0 }
    }

    fn picture(&mut self, image: &Arc<Pixmap>) -> Arc<Pixmap> {
        if self.masks > 0 {
            return Arc::clone(image);
        }
        if let Some((from, made)) = &self.turned
            && std::ptr::eq(from.as_ptr(), Arc::as_ptr(image))
        {
            return Arc::clone(made);
        }
        let made = Arc::new(black_pixmap(image));
        self.turned = Some((Arc::downgrade(image), Arc::clone(&made)));
        made
    }
}

impl<T: Target> Target for Blacked<'_, T> {
    fn to_px(&self) -> Affine {
        self.inner.to_px()
    }

    fn size(&self) -> (f64, f64) {
        self.inner.size()
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        self.inner.fill(path, &black_paint(paint), even_odd);
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        self.inner.fill_with_paint_transform(path, &black_paint(paint), even_odd, paint_transform);
    }

    fn stroke_with_paint_transform(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint, paint_transform: Affine) {
        self.inner.stroke_with_paint_transform(path, stroke, &black_paint(paint), paint_transform);
    }

    fn min_stroke(&self) -> f64 {
        self.inner.min_stroke()
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, sigma: f64, draw: F) {
        self.inner.push_blur(sigma);
        draw(self);
        self.inner.pop_blur();
    }

    fn push_blur(&mut self, sigma: f64) {
        self.inner.push_blur(sigma);
    }

    fn pop_blur(&mut self) {
        self.inner.pop_blur();
    }

    fn can_blur(&self) -> bool {
        self.inner.can_blur() && self.inner.can_mask()
    }

    fn blur_pixels_per_unit(&self) -> f64 {
        self.inner.blur_pixels_per_unit()
    }

    fn can_mask(&self) -> bool {
        self.inner.can_mask()
    }

    fn push_mask(&mut self, layer: &Layer) {
        self.masks = self.masks.saturating_add(1);
        self.inner.push_mask(layer);
    }

    fn mask_content(&mut self) {
        self.masks = self.masks.saturating_sub(1);
        self.inner.mask_content();
    }

    fn pop_mask(&mut self) {
        self.inner.pop_mask();
    }

    fn push_transform(&mut self, transform: Affine) {
        self.inner.push_transform(transform);
    }

    fn pop_transform(&mut self) {
        self.inner.pop_transform();
    }

    fn layer_pixels(&self, layer: &Layer) -> Option<u64> {
        self.inner.layer_pixels(layer)
    }

    fn print_ink_bounds(&mut self, bounds: Rect) {
        self.inner.print_ink_bounds(bounds);
    }

    fn push_clip(&mut self, path: &BezPath) {
        self.inner.push_clip(path);
    }

    fn pop_clip(&mut self) {
        self.inner.pop_clip();
    }

    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        let image = self.picture(image);
        self.inner.image(&image, place);
    }

    fn image_cells(&mut self, image: &Arc<Pixmap>, cells: &[ImageCell]) {
        let image = self.picture(image);
        self.inner.image_cells(&image, cells);
    }

    fn paints_pixels(&self) -> bool {
        self.inner.paints_pixels()
    }

    fn shares_images(&self) -> bool {
        self.inner.shares_images()
    }

    fn mark(&self) -> usize {
        self.inner.mark()
    }

    fn rewind(&mut self, mark: usize) {
        self.inner.rewind(mark);
    }

    fn recorded(&self) -> usize {
        self.inner.recorded()
    }

    fn wants_labels(&self) -> bool {
        self.inner.wants_labels()
    }

    fn begin_shape(&mut self, label: &ShapeLabel<'_>) {
        self.inner.begin_shape(label);
    }

    fn end_shape(&mut self) {
        self.inner.end_shape();
    }

    fn begin_words(&mut self, words: &str) {
        self.inner.begin_words(words);
    }

    fn end_words(&mut self) {
        self.inner.end_words();
    }

    fn wants_text(&self) -> bool {
        self.inner.wants_text()
    }

    fn text_stretches(&mut self, run: &TextRun<'_>) -> Vec<Range<usize>> {
        self.inner.text_stretches(&TextRun { color: black(run.color), ..*run })
    }

    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        self.inner.text_run(&TextRun { color: black(run.color), ..*run })
    }

    fn pixel_rect(&self) -> Rect {
        self.inner.pixel_rect()
    }

    fn blur_layer_pixels(&self, paper: Rect, spread_px: f64) -> u64 {
        self.inner.blur_layer_pixels(paper, spread_px)
    }

    fn paper_view(&self) -> Option<Rect> {
        self.inner.paper_view()
    }

    fn check(&self, path: &BezPath, margin_px: f64) -> Result<bool, Refused> {
        self.inner.check(path, margin_px)
    }

    fn bring_in(&self, path: BezPath, stroke: bool, margin_px: f64) -> Result<Option<(BezPath, bool)>, Refused> {
        self.inner.bring_in(path, stroke, margin_px)
    }
}

/// Every pixel of `rgba`, premultiplied RGBA bytes, that is not white as black; its alpha stays. A white pixel is one whose red, green and blue are its alpha, and one that nothing covers is
/// left alone.
pub(crate) fn black_pixels(rgba: &mut [u8]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let [red, green, blue, alpha] = *pixel;
        if [red, green, blue] != [alpha; 3] {
            *pixel = [0, 0, 0, alpha];
        }
    }
}

/// `color` as black, unless it is white; its alpha stays.
fn black(color: Rgba) -> Rgba {
    if is_white(color) { color } else { Rgba { a: color.a, ..Rgba::BLACK } }
}

fn is_white(color: Rgba) -> bool {
    [color.r, color.g, color.b] == [u8::MAX; 3]
}

/// `paint` in black and white: a colour, or a gradient that is white where it was wholly white and black in between.
fn black_paint(paint: &Paint) -> Paint {
    match paint {
        Paint::Solid(color) => Paint::Solid(black(*color)),
        Paint::Gradient(gradient) => Paint::Gradient(Gradient { kind: gradient.kind, stops: black_stops(&gradient.stops) }),
    }
}

/// The stops of a gradient in black and white. Between two white stops it stays white, and so does the white beyond an end; between any other two it is black, with a
/// sharp change where the two meet. The alpha of every stop stays where it was.
fn black_stops(stops: &[GradientStop]) -> Vec<GradientStop> {
    let mut made = Vec::with_capacity(stops.len().saturating_add(2));
    for (n, stop) in stops.iter().enumerate() {
        let (before, after) = (n.checked_sub(1).and_then(|n| stops.get(n)), stops.get(n.saturating_add(1)));
        let side = |next: Option<&GradientStop>| is_white(stop.color) && next.is_none_or(|next| is_white(next.color));
        let (left, right) = (side(before), side(after));
        let shade = |white: bool| if white { stop.color } else { Rgba { a: stop.color.a, ..Rgba::BLACK } };
        if left == right {
            made.push(GradientStop { offset: stop.offset, color: shade(left) });
            continue;
        }
        // White on one side only. At an end the change is a little inside it, no more than half the way to the next stop.
        let inside = match (before, after) {
            (None, Some(next)) => stop.offset + WHITE_END.min((next.offset - stop.offset).max(0.0) / 2.0),
            (Some(last), None) => stop.offset - WHITE_END.min((stop.offset - last.offset).max(0.0) / 2.0),
            _ => stop.offset,
        };
        if before.is_none() {
            made.push(GradientStop { offset: stop.offset, color: stop.color });
        }
        made.push(GradientStop { offset: inside, color: shade(left) });
        made.push(GradientStop { offset: inside, color: shade(right) });
        if after.is_none() {
            made.push(GradientStop { offset: stop.offset, color: stop.color });
        }
    }
    made
}

/// `image` in black and white, pixel by pixel, alpha kept.
fn black_pixmap(image: &Pixmap) -> Pixmap {
    let mut made = image.clone();
    black_pixels(made.data_as_u8_slice_mut());
    made
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/effects/black/tests.rs"]
mod tests;
