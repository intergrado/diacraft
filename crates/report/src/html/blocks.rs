//! Writes blocks one after another, holding the lists open between them.

use super::lists::Lists;
use super::out::Out;
use super::{Headings, Options, Pictures, inline, tables};
use crate::block::Block;
use crate::error::Error;
use crate::outline::Entry;
use crate::picture::Picture;
use crate::run::Run;
use crate::text_kind::TextKind;

/// The blocks between two asks whether to go on.
const BLOCKS_PER_ASK: usize = 1_000;

/// Writes blocks into `out`.
pub(super) struct Writer<'t, 'a> {
    pub(super) out: Out<'t>,
    headings: Headings,
    /// What gives the pictures; none in a fragment, where a picture shows its alternative text.
    pictures: Option<&'a mut dyn Pictures>,
    options: Option<&'a Options<'a>>,
    lists: Lists,
    written: usize,
}

impl<'t, 'a> Writer<'t, 'a> {
    pub(super) fn new(out: Out<'t>, headings: Headings, pictures: Option<&'a mut dyn Pictures>, options: Option<&'a Options<'a>>) -> Self {
        Writer { out, headings, pictures, options, lists: Lists::default(), written: 0 }
    }

    /// Writes `block`; `entry` is its outline entry when it is a listed heading.
    pub(super) fn block(&mut self, block: &Block, entry: Option<&Entry>) -> Result<(), Error> {
        match block {
            Block::Text { kind: TextKind::ListItem { level, number }, runs } => {
                self.lists.item(&mut self.out, *level, *number)?;
                inline::runs(&mut self.out, runs, true)?;
            }
            Block::Text { kind: TextKind::ListMore { level }, runs } => {
                self.lists.more(&mut self.out, *level)?;
                self.element("<p>", runs, "</p>\n")?;
            }
            Block::Text { kind, runs } => {
                self.end_lists()?;
                self.text(kind, runs, entry)?;
            }
            Block::Table(table) => {
                self.end_lists()?;
                tables::write(&mut self.out, table)?;
            }
            Block::Picture(picture) => {
                self.end_lists()?;
                self.picture(picture)?;
            }
            Block::Rule => {
                self.end_lists()?;
                self.out.push("<hr>\n")?;
            }
        }
        self.written = self.written.saturating_add(1);
        if self.written.is_multiple_of(BLOCKS_PER_ASK) { self.ask() } else { Ok(()) }
    }

    /// Closes the lists open.
    pub(super) fn end_lists(&mut self) -> Result<(), Error> {
        self.lists.close(&mut self.out)
    }

    fn ask(&self) -> Result<(), Error> {
        self.options.map_or(Ok(()), Options::check_go_on)
    }

    fn element(&mut self, start: &str, runs: &[Run], end: &str) -> Result<(), Error> {
        self.out.push(start)?;
        inline::runs(&mut self.out, runs, true)?;
        self.out.push(end)
    }

    /// A paragraph, heading, quote or code block.
    fn text(&mut self, kind: &TextKind, runs: &[Run], entry: Option<&Entry>) -> Result<(), Error> {
        match kind {
            TextKind::Heading { level, anchor, .. } => {
                let anchor = entry.map(|entry| &entry.anchor).or(anchor.as_ref());
                if self.headings == Headings::Bold {
                    return self.element("<p><strong>", runs, "</strong></p>\n");
                }
                let n = level.saturating_add(1).clamp(2, 6);
                self.out.push(&format!("<h{n}"))?;
                if let Some(anchor) = anchor {
                    self.out.push(&format!(" id=\"{}\"", anchor.as_str()))?;
                }
                self.out.push(">")?;
                if let Some(entry) = entry {
                    self.out.push(&format!("{} ", entry.number))?;
                }
                self.element("", runs, &format!("</h{n}>\n"))
            }
            TextKind::Quote => self.element("<blockquote><p>", runs, "</p></blockquote>\n"),
            TextKind::Code => {
                self.out.push("<pre><code>")?;
                inline::runs(&mut self.out, runs, false)?;
                self.out.push("</code></pre>\n")
            }
            _ => self.element("<p>", runs, "</p>\n"),
        }
    }

    /// A figure: the picture's markup, asked for now, or its alternative text.
    fn picture(&mut self, picture: &Picture) -> Result<(), Error> {
        if self.pictures.is_some() {
            self.ask()?;
        }
        match self.pictures.as_mut() {
            Some(pictures) => {
                let class = if picture.wide { " class=\"wide\"" } else { "" };
                self.out.push(&format!("<figure{class}>\n"))?;
                if picture.alt.is_empty() {
                    self.out.push("<div>\n")?;
                } else {
                    self.out.push("<div role=\"img\" aria-label=\"")?;
                    self.out.escaped(&picture.alt)?;
                    self.out.push("\">\n")?;
                }
                let markup = pictures.markup(picture.slot, self.out.room()).map_err(Error::Picture)?;
                self.out.push(&markup)?;
                self.out.push("\n</div>\n")?;
            }
            None => {
                self.out.push("<figure>\n")?;
                if !picture.alt.is_empty() {
                    self.out.push("<p>")?;
                    inline::lines(&mut self.out, &picture.alt)?;
                    self.out.push("</p>\n")?;
                }
            }
        }
        if !picture.caption.is_empty() {
            self.element("<figcaption>", &picture.caption, "</figcaption>\n")?;
        }
        self.out.push("</figure>\n")
    }
}
