//! The walk through a report, block by block, into the flow the Word writer is made from.

use craft_flow::{FBlock, Flow, Inline, Kind, Meta, Para};
use craft_wordmodel::{ParaProps, SectionProps};
use diacraft_report::{Block, Entry, Outline, Picture, Report, Run, Table, TextKind};

use crate::bookmarks::Bookmarks;
use crate::contents;
use crate::error::Error;
use crate::lists::Lists;
use crate::options::Options;
use crate::pictures::{self, PngPictures};
use crate::runs::{Look, clean, inlines};
use crate::sections;
use crate::tables;

/// The size in points of a heading without a number, by its level from 1; the deepest size holds for deeper ones.
const HEADING_SIZES: [f32; 4] = [18.0, 15.0, 13.0, 12.0];

/// The most levels of a heading style.
const HEADING_STYLES: u8 = 6;

/// How far a list's further paragraph stands in, for each level, in points: the indents of the list levels.
const LIST_INDENT: f32 = 36.0;

/// The walk, and what it has made so far.
struct Walk<'a> {
    bookmarks: Bookmarks,
    options: &'a Options<'a>,
    blocks: Vec<FBlock>,
    headings: Vec<(usize, u8)>,
    whole_rows: Vec<Vec<bool>>,
    lists: Lists,
    /// Whether the blocks made last stand on a turned page.
    turned: bool,
    /// The end of the turned section, waiting for a block to follow it: with none the turned section is the last one.
    ended: bool,
    picture_bytes: usize,
}

/// The flow of a report, with what a flow cannot say.
pub(crate) struct Built {
    pub(crate) flow: Flow,
    /// The last section of the document; the others end at a paragraph of the flow.
    pub(crate) last_section: SectionProps,
    /// Each listed heading: the index of its paragraph in the body and its level counted from 0.
    pub(crate) headings: Vec<(usize, u8)>,
    /// For each table in order, which of its rows are short.
    pub(crate) whole_rows: Vec<Vec<bool>>,
}

impl<'a> Walk<'a> {
    fn new(bookmarks: Bookmarks, options: &'a Options<'a>) -> Walk<'a> {
        Walk {
            bookmarks,
            options,
            blocks: Vec::new(),
            headings: Vec::new(),
            whole_rows: Vec::new(),
            lists: Lists::default(),
            turned: false,
            ended: false,
            picture_bytes: 0,
        }
    }

    /// The title, the subtitle and the lines under it, each only when there is one.
    fn front(&mut self, report: &Report) {
        if !report.title.is_empty() {
            let title = Inline::Text(clean(&report.title), craft_flow::Fmt::default());
            self.blocks.push(FBlock::Para(Para { kind: Kind::Title, inlines: vec![title], ..Para::default() }));
        }
        if !report.subtitle.is_empty() {
            let subtitle = Inline::Text(clean(&report.subtitle), craft_flow::Fmt::default());
            let extra = Some(Box::new(ParaProps { style: Some("Subtitle".to_owned()), ..ParaProps::default() }));
            self.blocks.push(FBlock::Para(Para { inlines: vec![subtitle], extra, ..Para::default() }));
        }
        for (name, value) in &report.facts {
            let runs = [bold(format!("{name}: ")), Run::plain(value.clone())];
            let text = inlines(&runs, Look::default(), &self.bookmarks);
            self.blocks.push(FBlock::Para(Para { inlines: text, ..Para::default() }));
        }
    }

    /// Ends the section and starts the next when the block to come is turned and the last were not, or the other way.
    fn turn(&mut self, turned: bool) {
        if self.ended {
            self.ended = false;
            sections::close(&mut self.blocks, sections::sheet(self.options.paper, true));
            self.turned = false;
        }
        if turned && !self.turned {
            // Two turned pages in a row have nothing upright between them.
            if !self.blocks.is_empty() && !sections::ends_section(&self.blocks) {
                sections::close(&mut self.blocks, sections::sheet(self.options.paper, false));
            }
            self.turned = true;
        }
    }

    fn text(&mut self, kind: &TextKind, runs: &[Run], entry: Option<&Entry>) {
        if !matches!(kind, TextKind::ListItem { .. } | TextKind::ListMore { .. }) {
            self.lists.end();
        }
        let paragraph = match kind {
            TextKind::Paragraph => self.paragraph(runs),
            TextKind::Quote => Para { kind: Kind::Quote, ..self.paragraph(runs) },
            TextKind::Code => Para { kind: Kind::Code, ..self.paragraph(runs) },
            TextKind::Heading { level, anchor, .. } => match entry {
                Some(entry) => self.numbered_heading(*level, runs, entry),
                None => self.plain_heading(*level, anchor.as_ref().and_then(|anchor| self.bookmarks.name(anchor)).map(str::to_owned), runs),
            },
            TextKind::ListItem { level, number } => {
                let list = self.lists.item(*level, *number);
                Para { list: Some(list), ..self.paragraph(runs) }
            }
            TextKind::ListMore { level } => {
                let indent = LIST_INDENT * (f32::from(*level) + 1.0);
                let extra = Some(Box::new(ParaProps { style: Some("ListParagraph".to_owned()), ..ParaProps::default() }));
                Para { item: Some(*level), spacing: craft_flow::Spacing { left: Some(indent), ..Default::default() }, extra, ..self.paragraph(runs) }
            }
        };
        self.blocks.push(FBlock::Para(paragraph));
    }

    fn paragraph(&self, runs: &[Run]) -> Para {
        Para { inlines: inlines(runs, Look::default(), &self.bookmarks), ..Para::default() }
    }

    /// A heading with a number: a heading style, its bookmark and the number the list of the document gives it.
    fn numbered_heading(&mut self, level: u8, runs: &[Run], entry: &Entry) -> Para {
        let mut text = self.bookmark(self.bookmarks.name(&entry.anchor).map(str::to_owned));
        text.extend(inlines(runs, Look::default(), &self.bookmarks));
        self.headings.push((self.blocks.len(), level.saturating_sub(1)));
        Para { kind: Kind::Heading(level.min(HEADING_STYLES)), inlines: text, keep_next: true, ..Para::default() }
    }

    /// A heading without a number: a bold paragraph of the size of its level, with no outline level, so that the contents leave it out.
    fn plain_heading(&self, level: u8, bookmark: Option<String>, runs: &[Run]) -> Para {
        let size = HEADING_SIZES.get(usize::from(level.saturating_sub(1))).or(HEADING_SIZES.last()).copied();
        let mut text = self.bookmark(bookmark);
        text.extend(inlines(runs, Look { bold: true, size }, &self.bookmarks));
        Para { inlines: text, keep_next: true, ..Para::default() }
    }

    fn bookmark(&self, name: Option<String>) -> Vec<Inline> {
        name.map(Inline::Anchor).into_iter().collect()
    }

    fn table(&mut self, table: &Table) {
        self.lists.end();
        let width = sections::sheet(self.options.paper, self.turned).text_width();
        for (part, whole) in tables::tables(table, width, &self.bookmarks) {
            // Two tables with nothing between them become one in Word.
            if matches!(self.blocks.last(), Some(FBlock::Table(_))) {
                self.blocks.push(FBlock::Para(Para::default()));
            }
            self.blocks.push(FBlock::Table(part));
            self.whole_rows.push(whole);
        }
    }

    fn picture(&mut self, picture: &Picture, pictures: &mut dyn PngPictures) -> Result<(), Error> {
        self.lists.end();
        self.options.check_go_on()?;
        let png = pictures.png(picture.slot).map_err(Error::Picture)?;
        self.picture_bytes = self.picture_bytes.saturating_add(png.len());
        if self.picture_bytes > self.options.most_bytes() {
            return Err(Error::TooLarge);
        }
        let section = sections::sheet(self.options.paper, self.turned);
        self.blocks.extend(pictures::blocks(picture, png, &section, &self.bookmarks));
        self.ended = self.turned;
        Ok(())
    }

    fn rule(&mut self) {
        self.lists.end();
        self.blocks.push(FBlock::Para(Para { kind: Kind::Rule, ..Para::default() }));
    }

    /// The end: a document ends with a paragraph, and a turned last page stays the last section.
    fn finish(mut self, title: String) -> Built {
        if matches!(self.blocks.last(), Some(FBlock::Table(_))) {
            self.blocks.push(FBlock::Para(Para::default()));
        }
        let last_section = sections::sheet(self.options.paper, self.turned);
        let meta = Meta { title, ..Meta::default() };
        Built { flow: Flow { blocks: self.blocks, meta }, last_section, headings: self.headings, whole_rows: self.whole_rows }
    }
}

/// Makes the flow of `report`, asking `pictures` for each picture as it is reached.
pub(crate) fn build(report: &Report, outline: &Outline, pictures: &mut dyn PngPictures, options: &Options<'_>) -> Result<Built, Error> {
    let mut walk = Walk::new(Bookmarks::of(report, outline), options);
    walk.front(report);
    walk.blocks.extend(contents::blocks(report, outline, &walk.bookmarks));
    let turned = turned(report.blocks());
    let mut entries = outline.entries().iter().peekable();
    for (at, block) in report.blocks().iter().enumerate() {
        let entry = entries.next_if(|entry| entry.block == at);
        walk.turn(turned.get(at).copied().unwrap_or(false));
        match block {
            Block::Text { kind, runs } => walk.text(kind, runs, entry),
            Block::Table(table) => walk.table(table),
            Block::Picture(picture) => walk.picture(picture, pictures)?,
            Block::Rule => walk.rule(),
        }
    }
    Ok(walk.finish(clean(&report.title)))
}

/// For each of `blocks`, whether it stands on a page turned on its side: a picture that asks for it, and the headings right above it.
fn turned(blocks: &[Block]) -> Vec<bool> {
    let mut turned = vec![false; blocks.len()];
    let mut takes_along = false;
    for (block, turned) in blocks.iter().zip(&mut turned).rev() {
        *turned = match block {
            Block::Picture(picture) => picture.wide,
            Block::Text { kind: TextKind::Heading { .. }, .. } => takes_along,
            _ => false,
        };
        takes_along = *turned;
    }
    turned
}

fn bold(text: String) -> Run {
    Run { text, style: diacraft_report::Style { bold: true, ..Default::default() }, link: None }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/docx/src/flow/tests.rs"]
mod tests;
