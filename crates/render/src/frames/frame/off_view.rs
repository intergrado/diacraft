//! Whether a shape is far enough from the view that building its geometry is not worth it.

use diacraft_doc::SheetRef;
use kurbo::{Affine, Rect};

use crate::cells::read::Cx;
use crate::painting::target::Target;

/// Whether a shape's frame, with a margin, is wholly off the view (a shortcut before building its geometry; paths that leave their
/// frame by more than the margin are not drawn when the frame is off the view, which is rare). `further` widens the margin, in paper
/// inches.
pub(super) fn is_off_view<T: Target>(canvas: &T, to_paper: Affine, width: f64, height: f64, further: f64) -> bool {
    let frame = Rect::new(0.0, 0.0, width, height).abs();
    let margin_paper = further + 3.0 + 3.0 * (width.abs().max(height.abs()) * to_paper.determinant().abs().sqrt());
    let det = to_paper.determinant().abs().sqrt().max(1.0e-12);
    let m = (margin_paper / det).min(1.0e12);
    let px = canvas.to_px().transform_rect_bbox(to_paper.transform_rect_bbox(frame.inflate(m, m)));
    if !(px.x0.is_finite() && px.y0.is_finite() && px.x1.is_finite() && px.y1.is_finite()) {
        // Not drawable: let `check` report it where the paths are.
        return false;
    }
    let view = canvas.pixel_rect();
    px.x1 < view.x0 || px.x0 > view.x1 || px.y1 < view.y0 || px.y0 > view.y1
}

/// The paper of the page of `sheet` in paper inches; `scale` takes drawing units to paper inches.
pub(super) fn paper_of(cx: &Cx<'_, '_>, sheet: &SheetRef, scale: f64) -> Rect {
    Rect::new(0.0, 0.0, cx.num(sheet, "PageWidth") * scale, cx.num(sheet, "PageHeight") * scale)
}
