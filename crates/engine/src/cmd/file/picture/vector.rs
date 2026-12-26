//! A vector picture of a part of a page: SVG, PDF, EMF or WMF, at its true size.

use diacraft_color::Rgba;
use diacraft_render::Renderer;
use diacraft_render::export::{ExportError, Exported, PageLayout, TextMode, export_limits};
use kurbo::Affine;

use super::Picture;
use super::ask::Ask;
use super::part::Part;
use super::scope::Scope;
use crate::Result;
use crate::error::{bad, export_failed, failed};

/// The longest side of a PDF's page, in inches: 14,400 units of 1/72 inch.
const MAX_PDF_INCHES: f64 = 200.0;
/// The units to the inch of an SVG: CSS pixels.
const SVG_UNITS: f64 = 96.0;

/// The picture of `part` as `ask` wants it.
pub(super) fn draw(cmd: &str, renderer: &mut Renderer, part: &Part, ask: &Ask) -> Result<Exported> {
    let paper = (!(ask.see_through || matches!(ask.scope, Scope::Selection(_)))).then_some(Rgba::WHITE);
    let title = match ask.scope {
        Scope::Selection(_) => None,
        _ => part.view.page(part.page).map(|p| p.name.to_string()),
    };
    // The paper covers the part, which may hang off the page.
    renderer.set_paper(paper);
    renderer.set_paper_box(Some(part.rect()));
    let exported = write(cmd, renderer, part, ask, paper, title);
    renderer.set_paper(None);
    renderer.set_paper_box(None);
    exported
}

fn write(cmd: &str, renderer: &mut Renderer, part: &Part, ask: &Ask, paper: Option<Rgba>, title: Option<String>) -> Result<Exported> {
    let limits = export_limits();
    let failure = |why: ExportError| export_failed(cmd, &why, || why.to_string());
    match ask.picture {
        Picture::Svg => {
            let options = diacraft_svg::SvgOptions {
                paper,
                text: ask.text,
                title,
                hidden: !matches!(ask.scope, Scope::Selection(_)),
                ..diacraft_svg::SvgOptions::default()
            };
            diacraft_svg::export_area(renderer, &part.view, part.page, layout(part, SVG_UNITS), &options, limits).map_err(failure)
        }
        Picture::Pdf => {
            if !(part.width <= MAX_PDF_INCHES && part.height <= MAX_PDF_INCHES) {
                let why = format!("{:.0} by {:.0} inches are past the {MAX_PDF_INCHES:.0} of a PDF page", part.width, part.height);
                return Err(failed(cmd, why));
            }
            let options = diacraft_pdf::PdfOptions { paper, text: ask.text, title, ..diacraft_pdf::PdfOptions::default() };
            let layout = layout(part, diacraft_pdf::POINTS_PER_INCH);
            diacraft_pdf::export_area(renderer, &part.view, part.page, layout, &options, limits).map_err(failure)
        }
        Picture::Emf => {
            let options = diacraft_emf::EmfOptions {
                paper,
                text: TextMode::AsText,
                max_bytes: diacraft_emf::limits::MAX_BYTES,
                // EMF+ records beside the GDI records, as on the clipboard: a reader of EMF+ keeps each line's caps and joins.
                dual: true,
            };
            diacraft_emf::export_area(renderer, &part.view, part.page, &area(part), &options, limits).map_err(|why| metafile_refusal(cmd, &why))
        }
        Picture::Wmf => {
            diacraft_emf::wmf::export_area(renderer, &part.view, part.page, &area(part), paper, limits).map_err(|why| metafile_refusal(cmd, &why))
        }
        Picture::Png | Picture::Jpeg | Picture::Gif | Picture::Tiff | Picture::Bmp => Err(bad(cmd, super::EXPORT_WORDS)),
    }
}

/// The part as a metafile takes it.
fn area(part: &Part) -> diacraft_emf::EmfArea {
    diacraft_emf::EmfArea { left: part.left, bottom: part.bottom, right: part.left + part.width, top: part.bottom + part.height }
}

/// Why no EMF or WMF was made.
fn metafile_refusal(cmd: &str, why: &ExportError) -> crate::EngineError {
    if diacraft_emf::is_nothing_drawn(why) {
        bad(cmd, "there is nothing to draw: no shape of the part is drawn")
    } else {
        export_failed(cmd, why, || why.to_string())
    }
}

/// The layout of the part at `units` to the inch.
fn layout(part: &Part, units: f64) -> PageLayout {
    let top = part.bottom + part.height;
    let to_px = Affine::new([units, 0.0, 0.0, -units, -part.left * units, top * units]);
    PageLayout { to_px, width: part.width * units, height: part.height * units }
}
