//! One sheet of a picture as an inline `<svg>` for a report, with the shapes' links.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::export::{ExportError, MAX_EXPORT_BYTES, TextMode};
use diacraft_render::print::{Sheet, draw_sheet};
use diacraft_render::{Renderer, SkipKind, Skipped};
use kurbo::Affine;

use super::HtmlLinks;
use crate::target::SvgTarget;

/// CSS pixels to a paper inch, as CSS itself counts them.
const PX_PER_INCH: f64 = 96.0;

/// A finished picture.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetSvg {
    /// The `<svg>` element alone, with no XML declaration, for a web page or a report to hold.
    pub svg: String,
    /// What was left out or drawn by a stand-in.
    pub skipped: Vec<Skipped>,
    /// The shapes, by page and `ID`, whose link was left out: an address none a web page may hold, or a link inside a link.
    pub dropped: HashSet<(u32, u32)>,
}

/// Draws `sheet` of `doc` as an `<svg>` of the sheet's size at 96 pixels to the inch, in the renderer's print colour. The shapes of `links` are wrapped in their link, and the ids of the
/// file start with the page's prefix. `said` is the picture's title and its description, and `room` the most bytes the picture may be: past it the export fails in words. Never panics.
pub fn sheet_svg(
    renderer: &mut Renderer,
    doc: &Document,
    sheet: &Sheet,
    links: &Arc<HtmlLinks>,
    said: (&str, &str),
    room: usize,
) -> Result<SheetSvg, ExportError> {
    if doc.page(sheet.page).is_none() {
        return Err(ExportError::NoSuchPage(sheet.page));
    }
    let (width, height) = (sheet.width * PX_PER_INCH, sheet.height * PX_PER_INCH);
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
        return Err(ExportError::TooLarge(format!("a picture of {} by {} inches", sheet.width, sheet.height)));
    }
    let cap = room.min(MAX_EXPORT_BYTES);
    let to_px = Affine::scale(PX_PER_INCH) * sheet.to_sheet;
    let mut target = SvgTarget::inline(to_px, (width, height), TextMode::AsText, cap, sheet.page, Arc::clone(links));
    let skipped = draw_sheet(renderer, doc, sheet, &mut target)?;
    if skipped.iter().any(|skip| skip.kind == SkipKind::Cancelled) {
        return Err(ExportError::Encode("the picture was stopped".to_owned()));
    }
    let (svg, dropped, _) = target.finish_with(Some(said.0), Some(said.1))?;
    if svg.len() > cap {
        return Err(ExportError::TooLarge(format!("the file would pass {cap} bytes")));
    }
    Ok(SheetSvg { svg, skipped, dropped })
}
