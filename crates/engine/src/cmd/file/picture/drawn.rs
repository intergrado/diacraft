//! A page of a drawing drawn as a picture, as `file.export` writes it and a drawing saved inside a picture holds it (W-R14).

use diacraft_color::Rgba;
use diacraft_doc::{Document, Page};
use diacraft_render::export::{ExportError, Exported, export_png};

use super::{EXPORT_WORDS, Picture, export_page};
use crate::Result;
use crate::cmd::file::drawing::Drawing;
use crate::cmd::file::export_renderer;
use crate::error::{bad, export_failed};

/// The pixels to the inch of a PNG when `dpi` is left out.
const DEFAULT_DPI: f64 = 96.0;

/// A page of a drawing and its picture.
pub(in crate::cmd::file) struct Drawn<'d> {
    pub(in crate::cmd::file) page: &'d Page,
    pub(in crate::cmd::file) exported: Exported,
}

/// The page `page` of `doc` (the first that is not a background when `None`) drawn as `drawing` says, by the renderer's own walk, as the window
/// draws it.
pub(in crate::cmd::file) fn draw_page<'d>(cmd: &str, doc: &'d Document, page: Option<u32>, drawing: &Drawing) -> Result<Drawn<'d>> {
    let page = export_page(cmd, doc, page)?;
    let paper = (!drawing.transparent).then_some(Rgba::WHITE);
    let title = Some(page.name.to_string());
    let text = drawing.text;
    let mut renderer = export_renderer();
    renderer.set_paper(paper);
    // A published PDF holds a layer's shapes by its Print cell; a picture shows what is on screen.
    renderer.set_layers_by_print(drawing.format == Picture::Pdf);
    let made: std::result::Result<Exported, ExportError> = match drawing.format {
        Picture::Png => export_png(&mut renderer, doc, page.id, drawing.dpi.unwrap_or(DEFAULT_DPI)),
        Picture::Svg => {
            let options = diacraft_svg::SvgOptions { paper, text, title, hidden: drawing.hidden, ..Default::default() };
            diacraft_svg::export_page(&mut renderer, doc, page.id, &options)
        }
        Picture::Pdf => {
            diacraft_pdf::export_page(&mut renderer, doc, page.id, &diacraft_pdf::PdfOptions { paper, text, title, ..Default::default() })
        }
        _ => return Err(bad(cmd, EXPORT_WORDS)),
    };
    Ok(Drawn { page, exported: made.map_err(|e| export_failed(cmd, &e, || e.to_string()))? })
}
