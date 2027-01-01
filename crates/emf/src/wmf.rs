//! A part of a page as a Windows Metafile.
//!
//! The part is drawn as a plain EMF in memory, see-through fills as opaque pieces and gradients as bands
//! and letters as their outlines. DiaCraft's own metafile reader plays it, and each item of its picture is written as WMF
//! records, so the two formats show one picture. What a WMF cannot hold is made here: curves become polygons, a clip that is no rectangle on
//! the page's axes cuts the fills, and a picture lies upright and opaque on the paper.

mod bitmap;
mod clip;
mod figures;
mod items;
mod tints;
mod units;
mod writer;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_metafile::{Detail, Picture};
use diacraft_render::export::{ExportError, Exported, TextMode};
use diacraft_render::{Limits, Renderer};

use crate::emf_area::EmfArea;
use crate::emf_options::EmfOptions;
use crate::limits::MAX_BYTES;

/// Writes the part `area` of `page` as a WMF at its true size, over `paper` if there is one.
///
/// The renderer and the limits are those of [`crate::export_area`], and so are the refusals: [`crate::is_nothing_drawn`] says that nothing is
/// drawn, and a cap passed is an [`ExportError::TooLarge`] in words. The width and height of what is returned are those of the EMF of the
/// part, in pixels at 96 to the inch.
pub fn export_area(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    area: &EmfArea,
    paper: Option<Rgba>,
    limits: Limits,
) -> Result<Exported, ExportError> {
    let options = EmfOptions { paper, text: TextMode::AsOutlines, max_bytes: MAX_BYTES, dual: false };
    let emf = crate::export_area(renderer, doc, page, area, &options, limits).map_err(in_wmf_words)?;
    let picture = diacraft_metafile::parse(&emf.bytes).map_err(|why| ExportError::Bug(format!("the EMF of the part does not read: {why:?}")))?;
    read_whole(&picture)?;
    let bytes = items::write(&picture, area, paper)?;
    Ok(Exported { bytes, width: emf.width, height: emf.height, skipped: emf.skipped, hidden_shapes: 0 })
}

/// A refusal of the EMF in between, in the words of what was asked for.
fn in_wmf_words(why: ExportError) -> ExportError {
    match why {
        ExportError::TooLarge(words) => {
            ExportError::TooLarge(words.replace("an EMF", "a WMF").replace("EMF", "WMF").replace("in the copy", "in the part"))
        }
        other => other,
    }
}

/// The reader took the whole EMF: a record it skipped or a cap it reached would leave part of the picture out.
fn read_whole(picture: &Picture) -> Result<(), ExportError> {
    if picture.report.count(Detail::CapReached) > 0 {
        return Err(ExportError::TooLarge("the WMF picture would be more than a reader takes".to_owned()));
    }
    for detail in [Detail::RecordSkipped, Detail::CutShort, Detail::BitmapUndecodable] {
        if picture.report.count(detail) > 0 {
            return Err(ExportError::Bug(format!("the EMF of the part does not read whole: {}", detail.name())));
        }
    }
    Ok(())
}
