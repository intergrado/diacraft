//! Where a click on a shape of a picture goes: the table of the shapes' links, and the links a picture gets from it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use diacraft_report::{Anchor, Link, Target};
use kurbo::{Affine, Rect};

use super::lay::Place;
use super::sheet::LinkTo;
use crate::POINTS_PER_INCH;
use crate::publish::{LinkTo as Charged, Links};
use crate::spoken::spoken;
use crate::target::labels::LinkBox;

/// The most links one picture holds.
const MOST_LINKS: usize = 5_000;

/// The most characters of what a screen reader says of a link.
pub(super) const MOST_IN_LINK_WORDS: usize = 1_000;

/// The links of the shapes of a report's pictures, by the page's `ID` and the shape's: where a click on each goes. One table serves every picture of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeLinks {
    by_shape: BTreeMap<(u32, u32), ShapeLink>,
}

/// The link of one shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeLink {
    /// `#` and the name of a heading of the report, such as `#element-1-3`, or an address that a click follows.
    pub href: String,
    /// What a screen reader says of the link: the name of the element.
    pub title: String,
    /// Whether the link lies over the shape's own words alone. For a shape that others stand in, such as a pool: a link over all of it would take every click in it.
    pub words_alone: bool,
}

/// A link of a shape that a picture shows: where it stands on its sheet, in inches from the sheet's top left, where it goes and what it says.
pub(super) struct PictureLink {
    pub(super) rect: Rect,
    pub(super) to: LinkTo,
    pub(super) words: String,
}

impl ShapeLinks {
    /// No links.
    pub fn new() -> ShapeLinks {
        ShapeLinks::default()
    }

    /// Gives shape `shape` of page `page` the link `link`; a second link of the same shape replaces the first.
    pub fn set_link(&mut self, page: u32, shape: u32, link: ShapeLink) {
        self.by_shape.insert((page, shape), link);
    }

    /// Adds every link of `more`; its link of a shape replaces the one of this table.
    pub fn add_all(&mut self, more: &ShapeLinks) {
        self.by_shape.extend(more.by_shape.iter().map(|(shape, link)| (*shape, link.clone())));
    }

    /// What the walk of a picture keeps the boxes of: each linked shape, with what its link is counted as costing.
    pub(super) fn charged(&self) -> Links {
        self.by_shape.iter().map(|(shape, link)| (*shape, Charged::Address(link.href.clone()))).collect()
    }

    /// The shapes whose link lies over their own words alone.
    pub(super) fn of_words_alone(&self) -> BTreeSet<(u32, u32)> {
        self.by_shape.iter().filter(|(_, link)| link.words_alone).map(|(shape, _)| *shape).collect()
    }

    /// The links a picture gets from the boxes of its linked shapes, in the order the shapes are painted, and how many are left out: a link to a heading the report does not hold,
    /// an address that a click does not follow and, past [`MOST_LINKS`], the links of the smallest boxes. A shape that shows nothing in the picture has no link and is not counted.
    pub(super) fn placed(
        &self,
        boxes: Vec<LinkBox>,
        places: &BTreeMap<Anchor, Place>,
        headings: &HashMap<Anchor, String>,
    ) -> (Vec<PictureLink>, usize) {
        let mut dropped = 0usize;
        let mut found = Vec::new();
        for shown in boxes {
            let Some(area) = shown.area.filter(|area| area.width() > 0.0 && area.height() > 0.0) else { continue };
            let Some(link) = self.by_shape.get(&shown.shape) else { continue };
            let Some(to) = target_of(&link.href).filter(|to| held(to, places)) else {
                dropped = dropped.saturating_add(1);
                continue;
            };
            let rect = Affine::scale(POINTS_PER_INCH.recip()).transform_rect_bbox(area);
            let words = words_of(&link.title, &to, headings);
            found.push(PictureLink { rect, to, words });
        }
        let (kept, over) = largest(found, MOST_LINKS, |link| link.rect.width() * link.rect.height());
        (kept, dropped.saturating_add(over))
    }
}

/// Where `href` goes: the heading it names, or the address a click follows. `None` for anything else.
fn target_of(href: &str) -> Option<LinkTo> {
    if let Some(name) = href.strip_prefix('#') {
        let anchor = Anchor::new(name, &[]);
        return (anchor.as_str() == name).then_some(LinkTo::Anchor(anchor));
    }
    let link = Link::address(href)?;
    (link.target() == Target::Address(href)).then(|| LinkTo::Address(href.to_owned()))
}

/// Whether the report holds where `to` goes.
fn held(to: &LinkTo, places: &BTreeMap<Anchor, Place>) -> bool {
    match to {
        LinkTo::Anchor(anchor) => places.contains_key(anchor),
        LinkTo::Address(_) => true,
    }
}

/// What a screen reader says of a link: the element's name in `title`, else the heading it goes to, else the address.
fn words_of(title: &str, to: &LinkTo, headings: &HashMap<Anchor, String>) -> String {
    let title = spoken(title, MOST_IN_LINK_WORDS);
    if !title.trim().is_empty() {
        return title;
    }
    match to {
        LinkTo::Anchor(anchor) => headings.get(anchor).cloned().unwrap_or_else(|| anchor.as_str().to_owned()),
        LinkTo::Address(address) => spoken(address, MOST_IN_LINK_WORDS),
    }
}

/// The `most` largest of `found` by `size`, in the order they are given, and how many are left out.
fn largest<T>(found: Vec<T>, most: usize, size: impl Fn(&T) -> f64) -> (Vec<T>, usize) {
    let over = found.len().saturating_sub(most);
    if over == 0 {
        return (found, 0);
    }
    let mut sized: Vec<(usize, f64, T)> = found.into_iter().enumerate().map(|(at, it)| (at, size(&it), it)).collect();
    sized.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    sized.truncate(most);
    sized.sort_unstable_by_key(|(at, ..)| *at);
    (sized.into_iter().map(|(.., it)| it).collect(), over)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/shape_links/tests.rs"]
mod tests;
