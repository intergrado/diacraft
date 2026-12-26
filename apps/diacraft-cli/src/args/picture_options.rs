//! The options of a picture, `--page`, `--dpi` and `--text`, read and checked against the type that is written.

use clap::ArgMatches;
use diacraft_engine::file::ExcalidrawExport;

use super::{Format, MAX_DPI, one, page_value};

/// The options of a picture: the page, the pixels to the inch and the text, each checked as it is read.
pub(super) struct PictureOptions {
    pub page: Option<usize>,
    pub dpi: Option<f64>,
    pub text: Option<String>,
}

impl PictureOptions {
    /// The options of a picture that `sub` was given.
    pub(super) fn read(sub: &ArgMatches) -> Result<PictureOptions, String> {
        let page = one(sub, "page")?.map(|value| page_value(&value)).transpose()?;
        let dpi = one(sub, "dpi")?.map(|value| dpi_value(&value)).transpose()?;
        let text = one(sub, "text")?.map(|value| text_value(&value).map(str::to_owned)).transpose()?;
        Ok(PictureOptions { page, dpi, text })
    }
}

/// The options of a picture that the type `format` has no use for.
pub(super) fn check_export_options(format: Format, dpi: Option<f64>, text: bool, transparent: bool) -> Result<(), String> {
    let is_given = dpi.is_some() || text || transparent;
    if format == Format::Excalidraw(ExcalidrawExport::Scene) && is_given {
        return Err(
            "--dpi, --text and --transparent are for a picture: an .excalidraw file holds the shapes of the page and not a picture of it".to_owned()
        );
    }
    if matches!(format, Format::Bpmn(_)) && is_given {
        return Err("--dpi, --text and --transparent are for a picture: a .bpmn file holds the model and the places of its shapes".to_owned());
    }
    if format == Format::Mermaid && is_given {
        return Err("--dpi, --text and --transparent are for a picture: a Mermaid flowchart holds the shapes of the page as text".to_owned());
    }
    let raster = matches!(format, Format::Png | Format::Jpg | Format::Gif | Format::Tiff | Format::Bmp | Format::Excalidraw(ExcalidrawExport::Png));
    let metafile = matches!(format, Format::Emf | Format::Wmf);
    if dpi.is_some() && !raster {
        return Err(
            "--dpi is for a PNG or another raster picture: an SVG is in CSS pixels, a PDF in points and an EMF or a WMF at its true size".to_owned()
        );
    }
    if text && (raster || metafile) {
        return Err("--text is for an SVG or a PDF: a raster picture has only pixels and an EMF or a WMF keeps its letters".to_owned());
    }
    if transparent && matches!(format, Format::Jpg | Format::Tiff | Format::Bmp | Format::Emf | Format::Wmf) {
        return Err("--transparent is for a PNG, a GIF, an SVG or a PDF".to_owned());
    }
    Ok(())
}

/// The pictures of a presentation are drawn one way: it takes none of the choices of a picture but the page.
pub(super) fn check_presentation_options(format: Format, dpi: Option<f64>, text: Option<&str>, transparent: bool) -> Result<(), String> {
    let given = [("--dpi", dpi.is_some()), ("--text", text.is_some()), ("--transparent", transparent)].into_iter().find(|(_, given)| *given);
    match given {
        Some((option, _)) if format == Format::Pptx => {
            Err(format!("{option} is for a picture: each slide of a presentation is a page as a picture on white paper, at one resolution"))
        }
        _ => Ok(()),
    }
}

/// The value of `--dpi`.
fn dpi_value(value: &str) -> Result<f64, String> {
    match value.parse::<f64>() {
        Ok(n) if n.is_finite() && n > 0.0 && n <= MAX_DPI => Ok(n),
        _ => Err(format!("--dpi must be a number above 0 and at most {MAX_DPI}")),
    }
}

/// The value of `--text`: `text` or `outlines`.
fn text_value(value: &str) -> Result<&str, String> {
    if matches!(value, "text" | "outlines") { Ok(value) } else { Err("--text must be `text` or `outlines`".to_owned()) }
}
