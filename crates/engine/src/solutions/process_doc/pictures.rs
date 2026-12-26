//! The pictures of a process report: what each shows, and how the writer of the web page has them drawn.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_pdf::prose::ShapeLinks;
use diacraft_render::print::{PrintColor, Sheet};
use diacraft_render::{Renderer, Skipped};
use diacraft_report::html;
use diacraft_svg::{HtmlLinks, sheet_svg};

/// The picture of one page of a report.
#[derive(Clone, Debug)]
pub struct PictureOf {
    /// The part of the page it shows, as large as that part is on paper, and the shapes it draws. Every writer draws this sheet.
    pub sheet: Sheet,
    /// The links from the shapes to their sections of the report.
    pub links: Arc<HtmlLinks>,
    /// The same links as the PDF takes them: its writer joins the tables of all pictures.
    pub shape_links: ShapeLinks,
    /// The page's name, the title of the picture.
    pub title: String,
    /// What the picture shows, in words.
    pub description: String,
}

/// The pictures of a report for the writer of the web page: each is drawn when the writer comes to it, so that one alone is in memory.
pub struct PagePictures<'a> {
    /// What draws them; it holds the fonts.
    pub renderer: &'a mut Renderer,
    /// The drawing the report was made of.
    pub doc: &'a Document,
    /// The pictures of the report by their slots.
    pub pictures: &'a [PictureOf],
    /// Whether they are in colour or in greys.
    pub color: PrintColor,
    /// What the pictures drawn so far left out or drew by a stand-in.
    pub skipped: Vec<Skipped>,
}

impl html::Pictures for PagePictures<'_> {
    fn markup(&mut self, slot: u32, room: usize) -> Result<String, String> {
        let pictures = self.pictures;
        let picture = usize::try_from(slot).ok().and_then(|slot| pictures.get(slot));
        let picture = picture.ok_or_else(|| format!("The report has no picture {slot}."))?;
        let before = self.renderer.print_color();
        self.renderer.set_print_color(self.color);
        let made = sheet_svg(self.renderer, self.doc, &picture.sheet, &picture.links, (picture.title.as_str(), picture.description.as_str()), room);
        self.renderer.set_print_color(before);
        let made = made.map_err(|e| format!("The picture of the page \"{}\" could not be drawn: {e}", picture.title))?;
        self.skipped.extend(made.skipped);
        Ok(made.svg)
    }
}
