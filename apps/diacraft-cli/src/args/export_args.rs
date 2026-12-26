//! What `export` was asked, read from the line.

use std::path::Path;

use clap::ArgMatches;
use diacraft_engine::file::DrawioImage;

use super::picture_options::{PictureOptions, check_export_options, check_presentation_options};
use super::{BpmnOptions, FontChoice, Format, PictureParams, bundled_fonts, flag, one, single_file};

/// What `export` was asked.
#[derive(Debug, PartialEq)]
pub struct ExportArgs {
    /// The drawing to read.
    pub file: String,
    /// `--page N`: the page's number, from 1, foreground pages first and then background pages, in the file's order; `None` is page 1.
    pub page: Option<usize>,
    /// `--out PATH`: where to write, and in what format (its extension).
    pub out: String,
    pub format: Format,
    /// `--dpi N`: pixels to the inch of a raster picture; `None` is 96.
    pub dpi: Option<f64>,
    /// `--text outlines`: every letter as outlines, in an SVG or a PDF.
    pub outlines: bool,
    /// `--transparent`: no white paper under the drawing.
    pub transparent: bool,
    /// The part of the drawing and the choices of the type; `None` when the line named none.
    pub picture: Option<PictureParams>,
}

impl ExportArgs {
    /// What the line of `export` asks.
    pub(super) fn read(sub: &ArgMatches, fonts: &mut FontChoice) -> Result<ExportArgs, String> {
        bundled_fonts(sub, fonts)?;
        let PictureOptions { page, dpi, text } = PictureOptions::read(sub)?;
        let transparent = flag(sub, "transparent")?;
        let picture = PictureParams::read(sub)?;
        let asked = BpmnOptions::read(sub)?;
        let file = single_file(sub, "`export` takes one drawing: a second file was given")?;
        let file = file.ok_or_else(|| "nothing to export: give the drawing's file".to_owned())?;
        let out = one(sub, "out")?.ok_or_else(|| "nowhere to write: give --out PATH".to_owned())?;
        let format = Format::of(&out).ok_or_else(|| {
            "--out must end in .png, .jpg, .gif, .tif, .bmp, .emf, .emz, .wmf, .wmz, .svg, .svgz, .pdf, .html, .pptx, .bpmn, .mmd, .mermaid, .excalidraw, \
             .excalidraw.png or .excalidraw.svg: that says what to write"
                .to_owned()
        })?;
        let format = asked.put_on(format)?;
        // The engine writes such a name as the diagram inside the picture, with every page: more than the one page asked for.
        if DrawioImage::of_path(Path::new(&out)).is_some() {
            return Err("a .drawio.svg or .drawio.png file holds the whole drawing inside its picture: `convert` writes it. \
                        For a picture of one page, end --out in .svg or .png"
                .to_owned());
        }
        if format == Format::Html {
            // A web page is made of SVG pictures on white paper: the choices of a raster or a see-through picture are not its.
            if dpi.is_some() {
                return Err("--dpi is for a PNG: the pictures of a web page are SVG, in CSS pixels".to_owned());
            }
            if transparent {
                return Err("--transparent is for a picture: a web page is drawn on white paper".to_owned());
            }
        }
        check_presentation_options(format, dpi, text.as_deref(), transparent)?;
        check_export_options(format, dpi, text.is_some(), transparent)?;
        if let Some(picture) = &picture {
            picture.check(format, page, transparent)?;
        }
        Ok(ExportArgs { file, page, out, format, dpi, outlines: text.as_deref() == Some("outlines"), transparent, picture })
    }
}
