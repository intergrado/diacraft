//! The part of a page a picture is of, as the pictures of a copy take shapes: the drawing to draw, and the box of paper it covers, exact
//! and not rounded to pixels.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::export::export_limits;
use diacraft_render::page_paper_size;
use kurbo::Rect;

// std's `Instant` panics in the browser, where the web build writes these pictures too; elsewhere it is std's.
use web_time::Instant;

use super::scope::Scope;
use crate::Result;
use crate::draw::{ClipboardPicture, PictureError, copy_shapes};
use crate::error::{bad, failed};

/// The drawing to draw, its page, and the box of paper inches that is drawn.
pub(super) struct Part {
    pub(super) view: Arc<Document>,
    pub(super) page: u32,
    /// From the page's lower-left corner, in inches.
    pub(super) left: f64,
    pub(super) bottom: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

impl Part {
    /// The part `scope` names of page `page` of `doc`.
    pub(super) fn of(cmd: &str, doc: &Document, page: u32, scope: &Scope) -> Result<Part> {
        let picture = match scope {
            Scope::Page => return Part::whole(cmd, doc, page),
            Scope::Content => ClipboardPicture::of_content(doc, page),
            Scope::Selection(ids) => copy_shapes(doc, page, ids).map_err(|problem| problem.into_engine(cmd))?.picture(),
        };
        let picture = picture.ok_or_else(|| failed(cmd, "the shapes could not be taken"))?;
        let until = Instant::now() + export_limits().frame_time.unwrap_or_default();
        let (view, page, area) = picture.exact_box(until).map_err(|why| refused(cmd, &why))?;
        Ok(Part { view, page, left: area.x0, bottom: area.y0, width: area.width(), height: area.height() })
    }

    fn whole(cmd: &str, doc: &Document, page: u32) -> Result<Part> {
        let (width, height) = page_paper_size(doc, page).ok_or_else(|| failed(cmd, "the page has no size, so there is nothing to export"))?;
        Ok(Part { view: Arc::new(doc.clone()), page, left: 0.0, bottom: 0.0, width, height })
    }

    /// The box in paper inches.
    pub(super) fn rect(&self) -> Rect {
        Rect::new(self.left, self.bottom, self.left + self.width, self.bottom + self.height)
    }
}

/// Why a part could not be measured, in words a person reads.
fn refused(cmd: &str, why: &PictureError) -> crate::EngineError {
    match why {
        PictureError::Nothing => bad(cmd, "there is nothing to draw: no shape of the part is drawn"),
        other => failed(cmd, other.to_string()),
    }
}
