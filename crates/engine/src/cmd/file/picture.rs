//! What a person may name to export to, the page they mean, and the pictures of a page or of shapes that are written so.

mod ask;
mod compressed;
pub(super) mod drawn;
pub(super) mod export;
mod options;
mod part;
mod raster;
mod scope;
mod vector;

use std::path::Path;

use diacraft_doc::{Document, Page};
use diacraft_picture::RasterFormat;

use self::compressed::Compressed;
use crate::Result;
use crate::error::bad;
use crate::file::DrawioImage;

/// The words of a name that is no export type: the file must end in one of the types a page may be exported to.
pub(super) const EXPORT_WORDS: &str =
    "the file name must end in .png, .jpg, .gif, .tif, .bmp, .emf, .emz, .wmf, .wmz, .svg, .svgz, .pdf, .html, .pptx, .drawio, .excalidraw or .bpmn";

/// What a person may name to export to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    Png,
    Jpeg,
    Gif,
    Tiff,
    Bmp,
    Emf,
    Wmf,
    Svg,
    Pdf,
}

impl Picture {
    /// The picture a diagram is inside.
    pub(super) fn holding(image: DrawioImage) -> Picture {
        match image {
            DrawioImage::Svg => Picture::Svg,
            DrawioImage::Png => Picture::Png,
        }
    }

    /// The picture `path` names, by its ending; the plain one for a compressed name.
    pub(super) fn of(path: &Path) -> Option<Picture> {
        if let Some(packed) = Compressed::of(path) {
            return Some(packed.plain);
        }
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "png" => Some(Picture::Png),
            "jpg" | "jpeg" | "jpe" | "jfif" => Some(Picture::Jpeg),
            "gif" => Some(Picture::Gif),
            "tif" | "tiff" => Some(Picture::Tiff),
            "bmp" | "dib" => Some(Picture::Bmp),
            "emf" => Some(Picture::Emf),
            "wmf" => Some(Picture::Wmf),
            "svg" => Some(Picture::Svg),
            "pdf" => Some(Picture::Pdf),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Picture::Png => "png",
            Picture::Jpeg => "jpg",
            Picture::Gif => "gif",
            Picture::Tiff => "tiff",
            Picture::Bmp => "bmp",
            Picture::Emf => "emf",
            Picture::Wmf => "wmf",
            Picture::Svg => "svg",
            Picture::Pdf => "pdf",
        }
    }

    /// The raster type, for a picture made of pixels; none for a vector one.
    pub(super) fn raster(self) -> Option<RasterFormat> {
        match self {
            Picture::Png => Some(RasterFormat::Png),
            Picture::Jpeg => Some(RasterFormat::Jpeg),
            Picture::Gif => Some(RasterFormat::Gif),
            Picture::Tiff => Some(RasterFormat::Tiff),
            Picture::Bmp => Some(RasterFormat::Bmp),
            Picture::Emf | Picture::Wmf | Picture::Svg | Picture::Pdf => None,
        }
    }
}

/// The page `page` of `doc`, or the first that is not a background when `None`: the page an export writes and `page.picture` draws.
pub(in crate::cmd) fn export_page<'d>(cmd: &str, doc: &'d Document, page: Option<u32>) -> Result<&'d Page> {
    match page {
        Some(id) => doc.page(id).ok_or_else(|| bad(cmd, format!("no page has id {id}"))),
        None => doc.first_foreground_page().map(|page| &**page).ok_or_else(|| bad(cmd, "the drawing has no pages")),
    }
}
