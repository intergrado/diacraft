//! The link annotations of a published file: one over the box of each linked shape, on the shape's own page, and in the page's structure tree where it has one.

use std::collections::BTreeMap;

use craft_pdf::write::{self, backend as krilla};
use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::destination::XyzDestination;
use krilla::geom::{Point, Rect as FileRect};
use krilla::page::Page;
use kurbo::Rect;

use super::tags::PageTree;
use super::{LinkTo, LinkWords, PublishOptions, PublishPage};
use crate::spoken::spoken;
use crate::target::labels::LinkBox;

/// The most characters of what a link says for itself: as UTF-16 they fit the longest text an archive file may hold (32,767 bytes).
const MOST_IN_WORDS: usize = 8_000;

/// The links of a file as they are written, page by page.
pub(super) struct LinkWriter<'a> {
    pages: &'a [PublishPage],
    words: &'a LinkWords,
    /// Where each page of the file first stands, by the page's ID.
    places: BTreeMap<u32, usize>,
    written: usize,
    left_out: usize,
}

impl<'a> LinkWriter<'a> {
    pub(super) fn new(pages: &'a [PublishPage], options: &'a PublishOptions) -> LinkWriter<'a> {
        let mut places = BTreeMap::new();
        for (n, page) in pages.iter().enumerate() {
            places.entry(page.sheet.page).or_insert(n);
        }
        LinkWriter { pages, words: &options.link_words, places, written: 0, left_out: 0 }
    }

    /// Writes the links of `found` onto `page`, which is as large as `paper` in points, and puts each in its element of `tree`. A link that cannot be written is counted. Gives the bytes of
    /// what the links say, and stops once they pass `left`.
    pub(super) fn write(&mut self, page: &mut Page<'_>, paper: Rect, found: Vec<LinkBox>, mut tree: Option<&mut PageTree>, left: u64) -> u64 {
        let mut said = 0u64;
        for link in found {
            if said > left {
                break;
            }
            match self.annotation(&link, paper) {
                Some(annotation) => {
                    match (&mut tree, link.element) {
                        (Some(tree), Some(element)) => {
                            let words = self.words_of(&link);
                            said = said.saturating_add(words.len() as u64);
                            tree.put(element, page.add_tagged_annotation(Annotation::new_link(annotation, Some(words))));
                        }
                        _ => page.add_annotation(annotation.into()),
                    }
                    self.written = self.written.saturating_add(1);
                }
                None => self.left_out = self.left_out.saturating_add(1),
            }
        }
        said
    }

    /// The links written and the links left out, in all pages so far.
    pub(super) fn counts(&self) -> (usize, usize) {
        (self.written, self.left_out)
    }

    /// What `link` says of itself: its own words, else its address or the name of the page it goes to, or its number where the page has no name.
    fn words_of(&self, link: &LinkBox) -> String {
        let own = self.words.get(&link.shape).map(String::as_str).filter(|words| !words.trim().is_empty());
        let words = match (own, &link.to) {
            (_, LinkTo::Refused) => String::new(),
            (Some(own), _) => own.to_owned(),
            (None, LinkTo::Address(address)) => address.clone(),
            (None, LinkTo::Page(id)) => {
                let place = self.places.get(id).copied().unwrap_or_default();
                let name = self.pages.get(place).map(|page| page.name.clone()).filter(|name| !name.trim().is_empty());
                name.unwrap_or_else(|| place.saturating_add(1).to_string())
            }
        };
        spoken(&words, MOST_IN_WORDS)
    }

    /// The annotation of `link`, cut to the page; `None` when the shape shows nothing on the page, the page it goes to is not in the file, or
    /// the address is not a web or mail address.
    #[expect(clippy::cast_possible_truncation, reason = "the link box is cut to the page, whose width and height fit f32")]
    fn annotation(&self, link: &LinkBox, paper: Rect) -> Option<LinkAnnotation> {
        let area = link.area?.intersect(paper);
        if area.width() <= 0.0 || area.height() <= 0.0 {
            return None;
        }
        let rect = FileRect::from_ltrb(area.x0 as f32, area.y0 as f32, area.x1 as f32, area.y1 as f32)?;
        let target = match &link.to {
            LinkTo::Page(id) => Target::Destination(XyzDestination::new(*self.places.get(id)?, Point::from_xy(0.0, 0.0)).into()),
            LinkTo::Address(address) => write::uri_target(address)?,
            LinkTo::Refused => return None,
        };
        Some(LinkAnnotation::new(rect, target))
    }
}
