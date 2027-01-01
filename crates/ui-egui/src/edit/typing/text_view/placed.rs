//! The text of the editor laid out, the drawing it belongs to, and where it stands.

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_render::ShapeText;
use egui::{Rect, vec2};
use kurbo::{Affine, Point, Rect as PaperRect};

use crate::edit::Cx;

/// The text of the editor laid out, the drawing it belongs to, and where it stands.
#[derive(Clone)]
pub(in crate::edit) struct Placed {
    pub doc: Arc<Document>,
    pub text: ShapeText,
    /// Takes the block's frame to the page's paper inches, upright: the shape's own transform, or the block upright about its middle when that is turned.
    pub upright: Affine,
    /// The current block and lines in the block's own frame.
    pub(super) extent: PaperRect,
    /// The ink and block already in the page picture, before this edit, in paper inches.
    pub(super) original: Option<PaperRect>,
    /// The shape of `doc` that holds the text: the one edited, or the one a new box will be.
    pub shape: u32,
}

impl Placed {
    /// The block on the screen: its top left corner, and its size in points.
    pub fn block(&self, cx: &Cx) -> Rect {
        let (w, h) = self.text.size;
        let top_left = self.upright * Point::new(0.0, h);
        let ppi = cx.view.scale();
        Rect::from_min_size(cx.screen_at((top_left.x, top_left.y)), vec2((w * ppi) as f32, (h * ppi) as f32))
    }

    /// How far the block and its lines reach across, in paper inches from the block's left side: a line that stands out of the block is part of the text.
    pub(super) fn sides(&self) -> (f64, f64) {
        let lines =
            self.text.laid.lines.iter().map(|line| (line.x, line.x + line.width)).filter(|(left, right)| left.is_finite() && right.is_finite());
        lines.fold((0.0, self.text.size.0), |(left, right), line| (left.min(line.0), right.max(line.1)))
    }

    /// The block on the screen with the lines that stand out of it at its sides: where a press is a press on the text.
    pub fn text_area(&self, cx: &Cx) -> Rect {
        let (block, (left, right)) = (self.block(cx), self.sides());
        let ppi = cx.view.scale();
        let at = |x: f64| block.left() + (x * ppi) as f32;
        Rect::from_x_y_ranges(at(left)..=at(right), block.y_range())
    }

    /// Redrawing the page here removes the old label even when the upright editor has moved or shrunk.
    pub(super) fn covered(&self) -> PaperRect {
        let edit = self.upright.transform_rect_bbox(self.extent);
        self.original.map_or(edit, |original| original.union(edit))
    }
}
