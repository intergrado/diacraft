//! The pictures of a process report written as a Word document: each page drawn as pixels on white when the writer comes to it, so that one picture at a time is held as pixels.
//! The writer is `diacraft_docx`, which the web module does not hold.

use diacraft_doc::Document;
use diacraft_docx::PngPictures;
use diacraft_render::export::{encode_png, lay_on_white};
use diacraft_render::{Renderer, SkipKind, Skipped, merge_skipped};

use super::PictureOf;
use crate::io::export::presentation::resolution;

/// What a picture that was not drawn in full is left out for: the writer has no picture to put in its place.
const NOT_DRAWN: [SkipKind; 4] = [SkipKind::ViewRefused, SkipKind::NoSuchPage, SkipKind::Cancelled, SkipKind::Recovered];

/// The pictures of a report for the writer of the Word document.
pub struct WordPictures<'a> {
    /// What draws them; it holds the fonts and says whether they are in colour or in greys.
    pub renderer: &'a mut Renderer,
    /// The drawing the report was made of.
    pub doc: &'a Document,
    /// The pictures of the report by their slots.
    pub pictures: &'a [PictureOf],
    /// What the pictures drawn so far left out or drew by a stand-in.
    pub skipped: Vec<Skipped>,
}

impl PngPictures for WordPictures<'_> {
    fn png(&mut self, slot: u32) -> Result<Vec<u8>, String> {
        let pictures = self.pictures;
        let picture = usize::try_from(slot).ok().and_then(|slot| pictures.get(slot));
        let picture = picture.ok_or_else(|| format!("The report has no picture {slot}."))?;
        let failed =
            |why: &str| format!(crate::said!("The picture of the page \"{title}\" could not be drawn: {why}"), title = picture.title, why = why);
        let px_per_inch = resolution((picture.sheet.width, picture.sheet.height));
        let mut drawn = self.renderer.render_sheet(self.doc, &picture.sheet, px_per_inch);
        if let Some(bad) = drawn.skipped.iter().find(|skip| NOT_DRAWN.contains(&skip.kind)) {
            return Err(failed(&bad.first));
        }
        lay_on_white(&mut drawn.rgba_premul);
        // Every pixel is opaque now, so the premultiplied pixels are the straight ones.
        let bytes = encode_png(drawn.width, drawn.height, &drawn.rgba_premul, Some(px_per_inch)).map_err(|why| failed(&why.to_string()))?;
        merge_skipped(&mut self.skipped, drawn.skipped);
        Ok(bytes)
    }
}
