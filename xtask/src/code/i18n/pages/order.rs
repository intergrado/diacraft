//! The pieces of each catalog in the order of their text: of a topic, of a page of the website and of the shared catalog.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use diacraft_help::{Block, Topic};

use super::SitePage;
use super::entries::{Area, COMMON, Entry};
use crate::pages::help::translated::pieces::{self, Piece};

/// What the catalogs are made of: the topics, the pieces of the pages and where each piece stands.
pub struct Order<'a> {
    topics: BTreeMap<String, Topic>,
    entries: &'a [Entry],
    pages: &'a [SitePage],
    stencils: BTreeSet<String>,
    at: BTreeMap<(bool, &'a str, &'a str), usize>,
    required: BTreeSet<(&'a str, &'a str)>,
}

impl<'a> Order<'a> {
    pub fn new(root: &Path, entries: &'a [Entry], pages: &'a [SitePage]) -> Result<Self, String> {
        let at =
            entries.iter().enumerate().map(|(n, entry)| ((entry.area == Area::Help, entry.context.as_str(), entry.english.as_str()), n)).collect();
        let mut required: BTreeSet<(&str, &str)> =
            pages.iter().flat_map(|page| &page.pieces).filter(|piece| piece.required).map(|piece| (piece.context, piece.english.as_str())).collect();
        required.extend(
            entries.iter().filter(|entry| entry.area == Area::Site && entry.kind == "frame").map(|e| (e.context.as_str(), e.english.as_str())),
        );
        Ok(Order { topics: pieces::topics(root)?, entries, pages, stencils: pieces::stencil_names(root), at, required })
    }

    pub fn topic(&self, id: &str) -> Option<&Topic> {
        self.topics.get(id)
    }

    /// The names of the catalogs that the source calls for: the topics, What's New aside, or the pages and the shared catalog.
    pub fn names(&self, area: Area) -> BTreeSet<&'a str> {
        self.entries.iter().filter(|entry| entry.area == area).flat_map(|entry| entry.files.iter().map(String::as_str)).collect()
    }

    /// The pieces of the catalog `name`; the shared catalog of the website may hold any piece of it.
    pub fn pieces(&self, area: Area, name: &str) -> Vec<Piece> {
        match area {
            Area::Help => self.topics.get(name).map(pieces::of).unwrap_or_default(),
            Area::Site if name == COMMON => self
                .entries
                .iter()
                .filter(|entry| entry.area == Area::Site)
                .map(|entry| Piece { context: entry.context.clone(), english: entry.english.clone() })
                .collect(),
            Area::Site => {
                let mut seen = BTreeSet::new();
                self.pages
                    .iter()
                    .filter(|page| page.name == name)
                    .flat_map(|page| &page.pieces)
                    .map(|piece| Piece { context: piece.context.to_owned(), english: piece.english.clone() })
                    .filter(|piece| seen.insert(piece.clone()))
                    .collect()
            }
        }
    }

    pub fn entry(&self, area: Area, piece: &Piece) -> Option<&'a Entry> {
        let n = self.at.get(&(area == Area::Help, piece.context.as_str(), piece.english.as_str()))?;
        self.entries.get(*n)
    }

    /// Whether the piece holds only names in the catalog `name`, so that it is filled with the English: in a topic alone, as every word of a page is translated.
    pub fn is_names(&self, area: Area, name: &str, piece: &Piece) -> bool {
        area == Area::Help && self.topics.get(name).is_some_and(|topic| pieces::is_names(topic, piece, &self.stencils))
    }

    /// Those of the catalogs `files` where the piece of `entry` is words that a person translates, and not only names.
    pub fn with_words<'f>(&self, entry: &Entry, files: &[&'f str]) -> Vec<&'f str> {
        let piece = Piece { context: entry.context.clone(), english: entry.english.clone() };
        files.iter().copied().filter(|file| !self.is_names(entry.area, file, &piece)).collect()
    }

    /// Whether the catalog `name` is where a release wants the row of the piece: every piece of a topic; of the website, a page's own pieces and, in the shared
    /// catalog, the pieces of several pages, older sections of the changelog aside.
    pub fn wanted(&self, area: Area, name: &str, piece: &Piece) -> bool {
        match area {
            Area::Help => true,
            Area::Site => {
                self.entry(area, piece).is_some_and(|entry| entry.files == [name])
                    && self.required.contains(&(piece.context.as_str(), piece.english.as_str()))
            }
        }
    }

    /// The pieces of the release of this version in What's New: all that stands before the second release's heading.
    pub fn current_release(topic: &Topic) -> Vec<Piece> {
        let mut cut = topic.clone();
        let mut headings = 0;
        let end = cut.doc.blocks.iter().position(|block| {
            headings += usize::from(matches!(block, Block::Heading { level: 2, .. }));
            headings == 2
        });
        if let Some(end) = end {
            cut.doc.blocks.truncate(end);
        }
        pieces::of(&cut)
    }
}
