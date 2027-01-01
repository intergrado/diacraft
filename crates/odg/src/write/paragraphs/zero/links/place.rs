//! Where each link of a text stands once the text is another one: the placing rule, which knows characters and no bytes of a file.
//!
//! A link is anchored to its characters. One that lies whole in the end or in the start that the two texts share goes with it: **the end is asked first for where a link starts and the start
//! for where it ends**, so what is typed at an edge of a link is outside it. Any other link is looked for by its words ([`super::words`]), and one whose words are nowhere stays round what is left of
//! it. Every pass is linear in the two texts, and the passes are held to a number (`words::MOST_LENGTHS`).

mod breaks;

use diacraft_fonts::script::{FontSlot, slot_of};
use diacraft_sort::SharedSort as _;

use super::super::{MEMORY_WORDS, Mapping};
use super::words::{Wanted, find_words};

/// Where a link stands in a text: the number of its paragraph, and the characters of it from `from` to before `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkPlace {
    pub paragraph: usize,
    pub from: usize,
    pub to: usize,
}

/// What becomes of a link when the text round it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlacedLink {
    /// It stands here: at one place, or, where a line break was put in it, at one in each paragraph, none of them empty.
    At(Vec<LinkPlace>),
    /// Its characters were taken out, and nothing was put in: it goes with them.
    Gone,
    /// The text round it was replaced, and its words are not found in the new one: it goes, and whoever saves says so.
    Lost,
}

/// A link put in the new text: its number, and its characters in the paragraphs joined by a line feed.
#[derive(Clone, Copy)]
struct Found {
    link: usize,
    from: usize,
    to: usize,
    holds: Holds,
}

/// What a link put in the new text has there. Where two would lie over each other the lesser gives way.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Holds {
    /// What was left or put in of it, which may be cut.
    Rest,
    /// Its words, in an end that the texts share only where the change is read as made before the link.
    ReadAsMoved,
    /// Its words.
    Words,
}

/// The two texts as the rule sees them, each its paragraphs joined by a line feed: `p` characters at the start are the same, and `s` at the end after those.
#[derive(Clone, Copy)]
struct Texts {
    p: usize,
    s: usize,
    old_len: usize,
    new_len: usize,
}

impl Texts {
    /// The place in the new text of the place `x` of the old one, which lies in the end they share.
    fn counted_from_end(&self, x: usize) -> usize {
        x.saturating_add(self.new_len).saturating_sub(self.old_len).min(self.new_len)
    }

    /// Where the end that is the same begins in the old text.
    fn old_tail(&self) -> usize {
        self.old_len.saturating_sub(self.s)
    }

    /// Whether the change took characters out and put none in.
    fn only_took_out(&self) -> bool {
        self.p.saturating_add(self.s) >= self.new_len
    }
}

/// Where each of `links`, which stand in the paragraphs `old`, stands in the paragraphs `new`: one answer for each, in their order. A link round no character, or one that lies over another before it,
/// is [`PlacedLink::Gone`]. `steps` counts the characters looked at. `Err` in words when there is no memory for the answer.
///
/// | What was done | The link |
/// |---|---|
/// | typed before it or at its start, or right after it | keeps its characters |
/// | typed, replaced or taken out inside it | stays round what is there |
/// | a line break typed in it | one place in each paragraph |
/// | line breaks put in or taken out in one edit, and nothing else | keeps all its characters, divided among the paragraphs |
/// | its characters taken out | [`PlacedLink::Gone`] |
/// | changes on both sides of it | is found by its words, where the changed stretch of both texts holds them equally often: at the same one of them |
/// | its words are not found | stays round the whole words left at its start or its end, and is [`PlacedLink::Lost`] when there are none |
pub fn place_links(old: &[&str], new: &[&str], links: &[LinkPlace], steps: &mut u64) -> Result<Vec<PlacedLink>, &'static str> {
    let mut out: Vec<PlacedLink> = Vec::new();
    out.try_reserve_exact(links.len()).map_err(|_| MEMORY_WORDS)?;
    out.resize(links.len(), PlacedLink::Gone);
    if links.is_empty() || new.is_empty() {
        return Ok(out);
    }
    let map = Mapping::of(old, new);
    let tail = Mapping::shared_end(old, new);
    let texts = Texts { p: map.p, s: map.s, old_len: map.old_len, new_len: map.new_len };
    *steps = steps.saturating_add(map.old_len as u64).saturating_add(map.new_len as u64).saturating_add(links.len() as u64);
    let stand = standing(old, links)?;
    let mut found: Vec<Found> = Vec::new();
    found.try_reserve_exact(stand.len()).map_err(|_| MEMORY_WORDS)?;
    let mut changed: Vec<Found> = Vec::new();
    for link in stand {
        if link.to <= texts.p {
            found.push(link);
        } else if link.from >= texts.old_len.saturating_sub(tail) {
            let holds = if link.from >= texts.old_tail() { Holds::Words } else { Holds::ReadAsMoved };
            found.push(Found { from: texts.counted_from_end(link.from), to: texts.counted_from_end(link.to), holds, ..link });
        } else {
            changed.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            changed.push(link);
        }
    }
    let gone = if texts.only_took_out() { PlacedLink::Gone } else { PlacedLink::Lost };
    for link in &changed {
        if let Some(slot) = out.get_mut(link.link) {
            *slot = gone.clone();
        }
    }
    find_changed(&texts, (old, new), &changed, &mut found, steps)?;
    let kept = apart(found, |link| {
        if let Some(slot) = out.get_mut(link) {
            *slot = gone.clone();
        }
    });
    let starts = starts_of(new)?;
    for link in kept {
        let places = in_paragraphs(&starts, &link)?;
        if let Some(slot) = out.get_mut(link.link) {
            *slot = if places.is_empty() { gone.clone() } else { PlacedLink::At(places) };
        }
    }
    Ok(out)
}

/// The links as places in the paragraphs joined by a line feed, in their order there: none empty, and none over another.
fn standing(old: &[&str], links: &[LinkPlace]) -> Result<Vec<Found>, &'static str> {
    let starts = starts_of(old)?;
    let mut out: Vec<Found> = Vec::new();
    out.try_reserve_exact(links.len()).map_err(|_| MEMORY_WORDS)?;
    for (link, at) in links.iter().enumerate() {
        let Some((start, len)) = starts.get(at.paragraph) else { continue };
        out.push(Found { link, from: start.saturating_add(at.from.min(*len)), to: start.saturating_add(at.to.min(*len)), holds: Holds::Words });
    }
    out.shared_sort_by_key(|link| (link.from, link.to));
    let mut floor = 0usize;
    out.retain(|link| {
        let stands = link.from < link.to && link.from >= floor;
        if stands {
            floor = link.to;
        }
        stands
    });
    Ok(out)
}

/// Puts in `found` the links `changed`, which lie in neither end that the texts share: by their words, else round what is left of them.
fn find_changed(
    texts: &Texts,
    (old, new): (&[&str], &[&str]),
    changed: &[Found],
    found: &mut Vec<Found>,
    steps: &mut u64,
) -> Result<(), &'static str> {
    let (Some(first), Some(last)) = (changed.first(), changed.last()) else { return Ok(()) };
    let (old, new) = (joined_text(old)?, joined_text(new)?);
    // The changed stretch of both texts, as wide as the links that reach out of it: what is added to it on either side is the same in both.
    let (lo, hi) = (first.from.min(texts.p), last.to.max(texts.old_tail()));
    if breaks::placed_by_breaks(texts, &old, &new, (lo, hi), changed, found, steps)? {
        return Ok(());
    }
    let wanted: Vec<Wanted> = changed.iter().map(|link| Wanted { from: link.from, to: link.to }).collect();
    let places = find_words((&old, (lo, hi)), (&new, (lo, texts.counted_from_end(hi))), &wanted, steps)?;
    for (link, place) in changed.iter().zip(places) {
        let at = match place {
            Some(at) => Some(Found { from: at, to: at.saturating_add(link.to.saturating_sub(link.from)), ..*link }),
            None => left_of(texts, &new, link),
        };
        found.extend(at.filter(|link| link.from < link.to));
    }
    Ok(())
}

/// What is left of a link whose words are not in the new text `new`: all of what stands there when the change lies inside it, else the whole words of the part of it that did not change.
fn left_of(texts: &Texts, new: &str, link: &Found) -> Option<Found> {
    let (starts_before, ends_after) = (link.from <= texts.p, link.to >= texts.old_tail());
    let end = texts.counted_from_end(link.to);
    let (from, to) = if starts_before && ends_after {
        (link.from, end)
    } else if starts_before {
        (link.from, last_word_end(new, link.from, texts.p)?)
    } else if ends_after {
        (first_word_start(new, texts.new_len.saturating_sub(texts.s), end)?, end)
    } else {
        return None;
    };
    Some(Found { from, to, holds: Holds::Rest, ..*link })
}

/// Where the last word that ends at or before the character `to` ends, among those from `from` on.
fn last_word_end(text: &str, from: usize, to: usize) -> Option<usize> {
    let mut chars = text.chars().skip(from).peekable();
    let mut end = None;
    for at in from..to {
        let c = chars.next()?;
        if !c.is_whitespace() && !joins(Some(c), chars.peek().copied()) {
            end = Some(at.saturating_add(1));
        }
    }
    end
}

/// Where the first word that starts at or after the character `from` starts, before `to`.
fn first_word_start(text: &str, from: usize, to: usize) -> Option<usize> {
    let mut before = from.checked_sub(1).and_then(|at| text.chars().nth(at));
    for (at, c) in (from..to).zip(text.chars().skip(from)) {
        if !c.is_whitespace() && !joins(before, Some(c)) {
            return Some(at);
        }
        before = Some(c);
    }
    None
}

/// Whether two characters that stand side by side are of one word: letters or digits both, and neither of a script that writes no space between its words.
pub(super) fn joins(left: Option<char>, right: Option<char>) -> bool {
    let of_a_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() && slot_of(c) != FontSlot::Asian);
    of_a_word(left) && of_a_word(right)
}

/// The links of `found` in the order they stand in, **none over another** ([`Holds`]): of two that hold alike the first stays. Says each link that is left with no character.
fn apart(mut found: Vec<Found>, mut dropped: impl FnMut(usize)) -> Vec<Found> {
    found.shared_sort_by_key(|link| (link.from, link.to));
    let mut kept: Vec<Found> = Vec::with_capacity(found.len());
    for mut link in found {
        while let Some(before) = kept.last_mut().filter(|before| before.to > link.from) {
            // (What is left of a link is cut where the other begins or ends, and words are not.)
            if before.holds < link.holds {
                before.to = if before.holds == Holds::Rest { link.from } else { before.from };
                if before.from < before.to {
                    break;
                }
                dropped(before.link);
                kept.pop();
            } else {
                link.from = if link.holds == Holds::Rest { before.to } else { link.to };
                break;
            }
        }
        if link.from < link.to {
            kept.push(link);
        } else {
            dropped(link.link);
        }
    }
    kept
}

/// Where each paragraph starts in the paragraphs joined by a line feed, and how many characters it has.
fn starts_of(paragraphs: &[&str]) -> Result<Vec<(usize, usize)>, &'static str> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    out.try_reserve_exact(paragraphs.len()).map_err(|_| MEMORY_WORDS)?;
    let mut at = 0usize;
    for paragraph in paragraphs {
        let len = paragraph.chars().count();
        out.push((at, len));
        at = at.saturating_add(len).saturating_add(1);
    }
    Ok(out)
}

/// The paragraphs joined by a line feed.
fn joined_text(paragraphs: &[&str]) -> Result<String, &'static str> {
    let mut out = String::new();
    let bytes = paragraphs.iter().fold(paragraphs.len(), |sum, p| sum.saturating_add(p.len()));
    out.try_reserve_exact(bytes).map_err(|_| MEMORY_WORDS)?;
    for (at, paragraph) in paragraphs.iter().enumerate() {
        if at > 0 {
            out.push('\n');
        }
        out.push_str(paragraph);
    }
    Ok(out)
}

/// The place of `link` in each paragraph it reaches into, the paragraphs starting at `starts`: a paragraph it has no character of has none.
fn in_paragraphs(starts: &[(usize, usize)], link: &Found) -> Result<Vec<LinkPlace>, &'static str> {
    let mut out = Vec::new();
    let first = starts.partition_point(|(start, _)| *start <= link.from).saturating_sub(1);
    for (paragraph, (start, len)) in starts.iter().enumerate().skip(first).take_while(|(_, (start, _))| *start < link.to) {
        let from = link.from.saturating_sub(*start).min(*len);
        let to = link.to.saturating_sub(*start).min(*len);
        if from < to {
            out.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            out.push(LinkPlace { paragraph, from, to });
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/links/place/tests.rs"]
mod tests;
