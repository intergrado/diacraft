//! A published file as it is written: page by page, then its contents list, its structure tree and its bytes.

use craft_pdf::write::Writer;
use diacraft_doc::Document;
use diacraft_render::print::draw_sheet;
use diacraft_render::{Renderer, SkipKind, Skipped, merge_skipped};
use krilla::surface::Surface;
use krilla::tagging::{TagGroup, TagTree};
use kurbo::{Affine, Rect};
use web_time::Instant;

use super::archive::ArchiveLevel;
use super::contents::outline;
use super::information::{information, language};
use super::links::LinkWriter;
use super::tags::PageTree;
use super::{PublishOptions, PublishPage, Published};
use crate::print::{MAX_PRINT_BYTES, MAX_PRINT_TIME, size_in_words};
use crate::spoken::spoken;
use crate::target::labels::LinkBox;
use crate::target::marks::Marks;
use crate::target::{PdfTarget, Pictures};
use crate::{ExportError, Failure, POINTS_PER_INCH, krilla};

/// The most characters of the name of a page in the structure tree.
const MOST_IN_NAME: usize = 1_000;

/// A file that is being written, and what is kept from page to page.
pub(super) struct FileWriter<'a> {
    renderer: &'a mut Renderer,
    doc: &'a Document,
    options: &'a PublishOptions,
    pages: &'a [PublishPage],
    links: LinkWriter<'a>,
    /// The part of the structure tree of each page written, where the file has one.
    parts: Vec<TagGroup>,
    /// The pictures of the file: each is made and counted once, however many pages draw it.
    pictures: Pictures,
    skipped: Vec<Skipped>,
    language: Option<String>,
    /// The level of the archive format the file is written in; `None` for a file that is no archive.
    level: Option<ArchiveLevel>,
    /// What the pages drawn so far are counted as costing, in bytes.
    spent: u64,
    deadline: Instant,
}

impl<'a> FileWriter<'a> {
    /// The writer of a file of `pages` with `pictures`, to be done before `deadline`.
    pub(super) fn new(
        renderer: &'a mut Renderer,
        doc: &'a Document,
        options: &'a PublishOptions,
        pages: &'a [PublishPage],
        (pictures, deadline): (Pictures, Instant),
    ) -> FileWriter<'a> {
        let (links, parts, skipped) = (LinkWriter::new(pages, options), Vec::new(), Vec::new());
        let language = language(options.language.as_deref(), doc);
        let level = ArchiveLevel::of(options, language.as_deref());
        FileWriter { renderer, doc, options, pages, links, parts, pictures, skipped, language, level, spent: 0, deadline }
    }

    /// Writes every page and the contents list, and gives the file, with what is known of its pictures.
    pub(super) fn write(mut self) -> Result<(Published, Pictures), Failure> {
        let mut settings = krilla::SerializeSettings { compress_content_streams: self.options.compress, ..Default::default() };
        if let Some(level) = self.level {
            settings.configuration = level.configuration()?;
        }
        let language = self.language.take();
        let mut writer = Writer::new_with_language(settings, information(self.options, self.doc), language.clone());
        let pages = self.pages;
        for (n, page) in pages.iter().enumerate() {
            self.page(&mut writer, n, page)?;
        }
        writer.document_mut().set_outline(outline(&self.options.contents, pages));
        if self.options.tags {
            let mut tree = TagTree::new().with_lang(language);
            self.parts.into_iter().for_each(|part| tree.push(part));
            writer.document_mut().set_tag_tree(tree);
        }
        let bytes = writer.finish().map_err(|error| match self.level {
            Some(level) => level.refused(error),
            None => error.into(),
        })?;
        // What the count could not see (fonts, the file's own structure) is judged by the file: compression only makes the content smaller.
        if bytes.len() > 2 * MAX_PRINT_BYTES {
            return Err(ExportError::TooLarge(format!("the file is {} bytes, past the {} it may be", bytes.len(), 2 * MAX_PRINT_BYTES)).into());
        }
        let (links_written, links_left_out) = self.links.counts();
        let published = Published { bytes, pages: pages.len(), skipped: self.skipped, links_written, links_left_out, archive: self.level };
        Ok((published, self.pictures))
    }

    #[expect(clippy::cast_possible_truncation, reason = "a sheet is at most 1,384 points, or a size Size::from_wh refuses when it does not fit f32")]
    fn page(&mut self, writer: &mut Writer, n: usize, page: &PublishPage) -> Result<(), ExportError> {
        if Instant::now() > self.deadline {
            let (seconds, place) = (MAX_PRINT_TIME.as_secs(), self.place(n, page));
            return Err(ExportError::TooLarge(format!("publishing took more than {seconds} seconds and came to {place}")));
        }
        let (width, height) = (page.sheet.width * POINTS_PER_INCH, page.sheet.height * POINTS_PER_INCH);
        let size = krilla::geom::Size::from_wh(width as f32, height as f32)
            .ok_or_else(|| ExportError::TooLarge(format!("{} is {width} by {height} points", self.place(n, page))))?;
        let mut pdf_page = writer.document_mut().start_page_with(krilla::page::PageSettings::new(size));
        let (found, mut tree) = self.draw(pdf_page.surface(), n, page)?;
        let limit = self.limit();
        let left = limit.saturating_sub(self.spent);
        self.spent = self.spent.saturating_add(self.links.write(&mut pdf_page, Rect::new(0.0, 0.0, width, height), found, tree.as_mut(), left));
        if self.spent > limit {
            return Err(self.too_large(n, page));
        }
        self.parts.extend(tree.map(PageTree::into_part));
        pdf_page.finish();
        Ok(())
    }

    /// Draws the page's sheet on `surface`, and gives the boxes of its linked shapes and the page's structure where the file has a tree.
    fn draw<'s>(&mut self, surface: Surface<'s>, n: usize, page: &PublishPage) -> Result<(Vec<LinkBox>, Option<PageTree>), ExportError>
    where
        'a: 's,
    {
        let sheet = &page.sheet;
        let size = (sheet.width * POINTS_PER_INCH, sheet.height * POINTS_PER_INCH);
        let left = self.limit().saturating_sub(self.spent);
        let to_px = Affine::scale(POINTS_PER_INCH) * sheet.to_sheet;
        let options = self.options;
        let marks = options.tags.then(|| Marks::new(sheet.page, spoken(&page.name, MOST_IN_NAME), self.level == Some(ArchiveLevel::Accessible)));
        let mut target = PdfTarget::new(surface, to_px, size, options.text, &mut self.pictures)
            .with_print_limits(sheet.clip_rect_in_page(), left)
            .with_links(&options.links, marks);
        let drawn = draw_sheet(self.renderer, self.doc, sheet, &mut target);
        let (found, tree) = (target.take_link_boxes(), target.take_tree());
        self.spent = self.spent.saturating_add(target.written());
        let skipped = match (drawn, target.finish()) {
            (Err(e), _) => return Err(e),
            (Ok(_), Err(ExportError::TooLarge(_))) => return Err(self.too_large(n, page)),
            (Ok(_), Err(e)) => return Err(e),
            (Ok(skipped), Ok(())) => skipped,
        };
        if skipped.iter().any(|s| s.kind == SkipKind::Cancelled) {
            return Err(ExportError::Encode("publishing was stopped".to_owned()));
        }
        merge_skipped(&mut self.skipped, skipped);
        Ok((found, tree))
    }

    /// The most bytes the pages may be counted as costing.
    fn limit(&self) -> u64 {
        u64::try_from(self.options.max_bytes.min(MAX_PRINT_BYTES)).unwrap_or(u64::MAX)
    }

    /// The pages passed [`FileWriter::limit`] at `page`.
    fn too_large(&self, n: usize, page: &PublishPage) -> ExportError {
        let (bytes, place) = (size_in_words(self.limit()), self.place(n, page));
        ExportError::TooLarge(format!("the drawing passed the {bytes} a file may hold, at {place}; publish fewer pages"))
    }

    /// Where the writing is, in words: the page's number and its name.
    fn place(&self, n: usize, page: &PublishPage) -> String {
        format!("page {} of {} ({})", n.saturating_add(1), self.pages.len(), page.name)
    }
}
