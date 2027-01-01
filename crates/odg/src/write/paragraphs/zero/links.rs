//! The two ends of a link among the elements of a paragraph written whole: a `text:a` wraps characters, so it is carried over as two elements of no character that know each other.
//!
//! Where a link stands in the new text is the rule's to say ([`place_links`], which knows no bytes). [`land_links`] puts its two ends there, and [`order_ends`] says what stands inside it where a mark
//! stands at one of its ends: what did before (`Zero::seq`), but that a link closes before another opens.
mod held;
mod place;
mod words;

pub use held::{TextLink, link_of, text_links};
pub use place::{LinkPlace, PlacedLink, place_links};

pub(crate) use held::links_by_stamps;
use std::collections::HashMap;

use diacraft_sort::SharedSort as _;

use super::{Block, Landed, MEMORY_WORDS, Target, Zero};

/// What the start or the end tag of a link is told by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LinkEnd {
    /// The number of the link in the text of the shape: that of its start tag among the elements (`Zero::seq`).
    pub link: usize,
    /// The end tag, and not the start tag.
    pub closes: bool,
    /// The link was divided, and this is not its first part: its start tag is written without its `xml:id`, which names one element.
    pub again: bool,
    /// Where the prefixes of the start tag's attributes are bound as they were.
    pub bound: Bound,
}

/// Where the names of the attributes of a link's start tag mean what they meant where it stood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bound {
    /// Wherever the paragraphs of the shape see the same declarations: no element round the link declares one of its prefixes but what is round the paragraphs too.
    Anywhere,
    /// In the paragraph of the file of this number, whose start tag declares one.
    Paragraph(usize),
    /// Nowhere: a `text:span` round it, which is written again without its declarations, declares one.
    Nowhere,
}

/// The memory the carry-over of the links of a block may hold beside its elements: the two texts, once each, when the block holds a link.
pub(crate) fn held_bytes(block: &Block<'_>, anchors: &HashMap<usize, Vec<Zero>>) -> u64 {
    let holds = |index: &usize| anchors.get(index).is_some_and(|zeros| zeros.iter().any(|z| z.link.is_some()));
    if !block.old.iter().any(|(index, _)| holds(index)) {
        return 0;
    }
    block.old.iter().chain(block.new).fold(0u64, |sum, (_, text)| sum.saturating_add(text.len() as u64).saturating_add(1))
}

/// Carries the links of the old paragraphs of one block over to where the new text has them ([`place_links`]), adding the two ends of each to `landed`. Gives how many are left out because the text
/// round them was replaced and their words are nowhere in it.
pub(super) fn land_links(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    steps: &mut u64,
    landed: &mut Vec<Landed>,
) -> Result<usize, &'static str> {
    let mut ends: Vec<(&Zero, &Zero)> = Vec::new();
    let mut places: Vec<LinkPlace> = Vec::new();
    for (paragraph, (index, _)) in block.old.iter().enumerate() {
        for (open, close) in pairs(anchors.get(index).map_or(&[][..], Vec::as_slice)) {
            *steps = steps.saturating_add(2);
            ends.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            places.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            ends.push((open, close));
            places.push(LinkPlace { paragraph, from: open.at, to: close.at });
        }
    }
    if ends.is_empty() {
        return Ok(0);
    }
    let old: Vec<&str> = block.old.iter().map(|(_, text)| *text).collect();
    let new: Vec<&str> = block.new.iter().map(|(_, text)| *text).collect();
    let mut lost = 0usize;
    for (ends, placed) in ends.into_iter().zip(place_links(&old, &new, &places, steps)?) {
        let parts = match placed {
            PlacedLink::At(parts) => parts,
            PlacedLink::Gone => continue,
            PlacedLink::Lost => {
                lost = lost.saturating_add(1);
                continue;
            }
        };
        for (part, at) in parts.into_iter().enumerate() {
            let Some((paragraph, _)) = block.new.get(at.paragraph) else { continue };
            land_ends(ends, part > 0, LinkPlace { paragraph: *paragraph, ..at }, landed)?;
        }
    }
    Ok(lost)
}

/// The start and the end of each link among `zeros`, the elements of one paragraph in the order they stand in.
pub(crate) fn pairs(zeros: &[Zero]) -> impl Iterator<Item = (&Zero, &Zero)> {
    let mut open: Option<&Zero> = None;
    zeros.iter().filter_map(move |z| {
        if z.link?.closes {
            return open.take().map(|open| (open, z));
        }
        open = Some(z);
        None
    })
}

/// Adds the two ends of a link to `landed`, round the characters of the new text that `at` names (its paragraph by its number in the model). `again`: the link was divided, and another part of it stands
/// before this one.
pub(crate) fn land_ends((open, close): (&Zero, &Zero), again: bool, at: LinkPlace, landed: &mut Vec<Landed>) -> Result<(), &'static str> {
    landed.try_reserve(2).map_err(|_| MEMORY_WORDS)?;
    for (end, place) in [(open, at.from), (close, at.to)] {
        let link = end.link.map(|link| LinkEnd { again, ..link });
        landed.push(Landed { target: Target::New(at.paragraph), zero: Zero { at: place, link, ..end.clone() } });
    }
    Ok(())
}

/// Takes out of `zeros`, in the order they are written ([`super::arrange`]), each link that has no character: one whose two ends the characters of a kept field have pushed together. Gives how many.
pub(crate) fn without_empty(zeros: &mut Vec<Zero>) -> usize {
    let mut open: Option<(usize, usize)> = None;
    let mut empty: Vec<usize> = Vec::new();
    for z in zeros.iter() {
        match z.link {
            Some(end) if !end.closes => open = Some((end.link, z.at)),
            Some(end) if open == Some((end.link, z.at)) => empty.push(end.link),
            _ => {}
        }
    }
    empty.sort_unstable();
    zeros.retain(|z| z.link.is_none_or(|end| empty.binary_search(&end.link).is_err()));
    empty.len()
}

/// Puts the elements at one place, `zeros` sorted by place and then as they stood, in an order the ends of links may stand in: a link closes before another opens, and neither end stands after a field
/// that begins there. Elements that stood so already keep their order.
pub(super) fn order_ends(zeros: &mut [Zero]) {
    // What each may stand after: the end of a link, a mark, the start of a link, a field with characters.
    let rank = |z: &Zero| match z.link {
        Some(end) if end.closes => 0u8,
        Some(_) => 2,
        None if z.len == 0 => 1,
        None => 3,
    };
    for here in zeros.chunk_by_mut(|a, b| a.at == b.at) {
        let mut worst = 0u8;
        let stands = here.iter().all(|z| {
            let own = rank(z);
            let after = z.link.is_none() || worst < 2 || (own == 2 && worst == 2);
            // (A mark after a field is moved to the field's end.)
            if own != 1 {
                worst = worst.max(own);
            }
            after
        });
        if !stands {
            here.shared_sort_by_key(rank);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/links/tests.rs"]
mod tests;
