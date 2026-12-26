//! A picture's own frame on a sheet that holds letters too: a matrix and a clip for the picture, put back after it.

use std::collections::HashMap;

use craft_pdf::write::backend as krilla;
use diacraft_render::Target as _;
use krilla::text::Font;
use kurbo::{Affine, Rect, Shape as _};

use super::PdfTarget;

impl PdfTarget<'_> {
    /// Runs `draw` with `to_px` as the matrix from paper inches to points and what is drawn clipped to `clip`, in those paper inches; then puts the matrix, the clip and what a print
    /// culls back as they were.
    pub(crate) fn with_frame<R>(&mut self, to_px: Affine, clip: Rect, draw: impl FnOnce(&mut Self) -> R) -> R {
        let (was_to_px, was_scale, was_page_to_px, was_print) = (self.to_px, self.scale, self.page_to_px, self.print);
        let mark = self.mark();
        self.to_px = to_px;
        self.scale = to_px.determinant().abs().sqrt();
        self.page_to_px = to_px;
        self.print = was_print.map(|_| clip);
        self.push_clip(&clip.to_path(0.1));
        let drawn = draw(self);
        self.rewind(mark);
        (self.to_px, self.scale, self.page_to_px, self.print) = (was_to_px, was_scale, was_page_to_px, was_print);
        drawn
    }

    /// Gives the target the fonts the file has already made, or takes them back: a face is read once for a file, not once for each sheet of it.
    pub(crate) fn swap_fonts(&mut self, fonts: &mut HashMap<u64, Option<Font>>) {
        std::mem::swap(&mut self.fonts, fonts);
    }
}
