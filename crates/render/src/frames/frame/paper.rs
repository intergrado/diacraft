//! The paper of a frame: the rectangle painted before any shape, the page's own or the one its caller gives.

use diacraft_color::Rgba;
use diacraft_doc::SheetRef;
use kurbo::{Rect, Shape as _};

use super::Frame;
use crate::painting::target::{Paint, Target};

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Fills the paper with `color`: the rectangle `over` when it is given, else the page's own (`PageWidth` and `PageHeight` are in drawing units),
    /// both in paper inches from the page's lower-left corner. A rectangle that is not finite or holds no area is not filled.
    pub(crate) fn paper(&mut self, page_id: u32, color: Rgba, over: Option<Rect>) {
        let rect = over.unwrap_or_else(|| {
            let sheet = SheetRef::Page(page_id);
            let s = self.page_scale(&sheet);
            Rect::new(0.0, 0.0, self.cx.num(&sheet, "PageWidth") * s, self.cx.num(&sheet, "PageHeight") * s)
        });
        let sides = [rect.x0, rect.y0, rect.x1, rect.y1];
        if !(sides.iter().all(|v| v.is_finite()) && rect.x1 > rect.x0 && rect.y1 > rect.y0) {
            return;
        }
        let path = rect.to_path(0.1);
        if let Ok(true) = self.canvas.check(&path, 0.0) {
            self.canvas.fill(&path, &Paint::Solid(color), false);
        }
    }
}
