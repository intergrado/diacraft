//! Where the links of a text stand once an edit has made another text of it.

use std::collections::HashSet;
use std::ops::RangeInclusive;
use std::sync::Arc;

use diacraft_doc::{OdfLinkPlace, OdfLinks, OdfText, Text, stamp_characters};

use super::{Links, count_links, in_order, links_in, listed_links};
use crate::write::paragraphs::runs::{Step, View, plan};
use crate::write::paragraphs::zero::Mapping;
use crate::write::paragraphs::zero::links::{LinkPlace, PlacedLink, TextLink, links_by_stamps, place_links};
use crate::write::runs_model::{ModelText, model_paragraphs};

/// The links of the text before an edit, as the edit moves them: where they stand now, and those that have no place.
#[derive(Default)]
struct Moved {
    standing: Vec<TextLink>,
    lost: HashSet<LinkName>,
}

/// A link by its paragraph and its run among those of the file.
type LinkName = (usize, usize);

/// What the markup beside `next` is to say of where its links stand (`OdfText.links`), once an edit has made `next` of `before` and carried the markup on.
///
/// The paragraphs that both texts have keep their links. Between two of those the links of the paragraphs before go to the paragraphs after by the placing rule ([`place_links`]). A paragraph that is
/// again as the file had it has again the links it was read with, if no other place has them. **`None` when each link of the file's stands where the file's paragraphs say**: a text that is what was
/// read holds no list.
///
/// What it holds already is given back where there is nothing to settle: `next` holds no link, or its markup is not that of `before`, or the text is one that no `.odg` holds. `steps` counts what is
/// looked at, and is linear in the two texts and their links.
pub fn links_after(before: &Text, next: &Text, steps: &mut u64) -> Option<Arc<OdfLinks>> {
    let odf = &next.ext.get()?.odf;
    let held = odf.links.as_ref().map(Arc::clone);
    if count_links(odf) == 0 {
        return held;
    }
    let Ok(new) = model_paragraphs(next, steps) else { return held };
    let read = links_by_stamps(&new.paras, &odf.paragraphs, steps);
    if let Some(listed) = listed_links(next, odf, &new.paras, steps) {
        return if is_as_read(odf, &listed.standing, &read, listed.lost) { None } else { held };
    }
    let Some(was) = before.ext.get().map(|data| &data.odf).filter(|was| was.paragraphs == odf.paragraphs) else { return held };
    let Ok(old) = model_paragraphs(before, steps) else { return held };
    let from = links_in((before, was), &old.paras, steps);
    let Ok(moved) = moved(&from, old, new, steps) else { return held };
    let Moved { standing, lost } = moved;
    let standing = with_those_read(standing, &read);
    let placed: HashSet<LinkName> = standing.iter().map(name_of).collect();
    let lost = from.lost.saturating_add(lost.difference(&placed).count()).min(count_links(odf).saturating_sub(placed.len()));
    if is_as_read(odf, &standing, &read, lost) {
        return None;
    }
    let places = standing.iter().filter_map(place_of).collect();
    Some(Arc::new(OdfLinks { characters: stamp_characters(next), lost: u32::try_from(lost).unwrap_or(u32::MAX), places }))
}

/// Whether the links `standing` are all that the file has, each where the file's paragraphs have it, `read` being the links of the paragraphs that the text has still.
fn is_as_read(odf: &OdfText, standing: &[TextLink], read: &[TextLink], lost: usize) -> bool {
    lost == 0 && standing.len() == count_links(odf) && standing == read
}

/// The links `from` of the text `old`, in the text `new`.
fn moved(from: &Links, old: ModelText<'_>, new: ModelText<'_>, steps: &mut u64) -> Result<Moved, &'static str> {
    let (old, new) = (characters(old), characters(new));
    let plan = plan(&old, &new, steps);
    let mut out = Moved::default();
    let mut links = from.standing.as_slice();
    // The paragraphs of the block in hand: those between two that both texts have.
    let (mut before, mut after): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    for step in &plan {
        match *step {
            Step::Keep { old: was, new: now } => {
                let block = take_before(&mut links, was);
                settle_block(block, (&old, &before), (&new, &after), steps, &mut out)?;
                before.clear();
                after.clear();
                let kept = take_before(&mut links, was.saturating_add(1));
                out.standing.extend(kept.iter().map(|link| TextLink { at: LinkPlace { paragraph: now, ..link.at }, ..link.clone() }));
            }
            Step::Edit { old: was, new: now } => {
                before.push(was);
                after.push(now);
            }
            Step::Insert { new: now } => after.push(now),
            Step::Remove { old: was } => before.push(was),
        }
    }
    settle_block(links, (&old, &before), (&new, &after), steps, &mut out)?;
    out.standing = joined(in_order(std::mem::take(&mut out.standing)));
    Ok(out)
}

/// The paragraphs of a text by their characters alone: a link stands on those, whatever formats them.
fn characters(text: ModelText<'_>) -> Vec<View> {
    text.paras.into_iter().map(|para| View { chars: para.chars, ..View::default() }).collect()
}

/// Takes the links that stand before the paragraph `end` off the front of `links`, which are in order.
fn take_before<'l>(links: &mut &'l [TextLink], end: usize) -> &'l [TextLink] {
    let (taken, rest) = links.split_at_checked(links.partition_point(|link| link.at.paragraph < end)).unwrap_or((links, &[]));
    *links = rest;
    taken
}

/// Puts the links `links`, which stand in the paragraphs `before` of the text `old`, in the paragraphs `after` of the text `new`.
fn settle_block(
    links: &[TextLink],
    (old, before): (&[View], &[usize]),
    (new, after): (&[View], &[usize]),
    steps: &mut u64,
    out: &mut Moved,
) -> Result<(), &'static str> {
    let Some(first) = before.first().filter(|_| !links.is_empty()) else { return Ok(()) };
    let (old, new) = (texts(old, before), texts(new, after));
    let places: Vec<LinkPlace> = links.iter().map(|link| LinkPlace { paragraph: link.at.paragraph.saturating_sub(*first), ..link.at }).collect();
    let mut placed = place_links(&old, &new, &places, steps)?;
    if let Some((parts, whole)) = made_one(links, &places, (&old, &new), steps) {
        let one = std::iter::once(PlacedLink::At(vec![whole])).chain(std::iter::repeat(PlacedLink::Gone));
        for (slot, place) in placed.get_mut(parts).into_iter().flatten().zip(one) {
            *slot = place;
        }
    }
    for (link, placed) in links.iter().zip(placed) {
        match placed {
            PlacedLink::At(parts) => {
                let of_the_text = |at: LinkPlace| Some(LinkPlace { paragraph: *after.get(at.paragraph)?, ..at });
                out.standing.extend(parts.into_iter().filter_map(of_the_text).map(|at| TextLink { at, ..link.clone() }));
            }
            PlacedLink::Gone => {}
            PlacedLink::Lost => {
                out.lost.insert(name_of(link));
            }
        }
    }
    Ok(())
}

/// A link that line breaks divided, where the edit of `old` into `new` lies inside it and took the breaks out: it is one again, round what is there now, so what was typed for a break is of the link.
/// Gives the numbers of its parts among `links`, which stand at `places`, and the one place in the new text.
///
/// No other link is moved into it: each stands before the edit or after it.
fn made_one(links: &[TextLink], places: &[LinkPlace], (old, new): (&[&str], &[&str]), steps: &mut u64) -> Option<(RangeInclusive<usize>, LinkPlace)> {
    if !links.windows(2).any(|pair| matches!(pair, [one, next] if name_of(one) == name_of(next))) {
        return None;
    }
    let Mapping { p, s, old_len, new_len } = Mapping::of(old, new);
    *steps = steps.saturating_add(old_len as u64).saturating_add(new_len as u64);
    let length = |text: &[&str], paragraph: usize| text.get(paragraph).map(|characters| characters.chars().count());
    // The paragraphs in which the edit begins and ends, each with its first character's place in the text.
    let paragraph_of = |place: usize| {
        let mut start = 0usize;
        for (paragraph, characters) in old.iter().enumerate() {
            let end = start.saturating_add(characters.chars().count());
            if place <= end {
                return Some((paragraph, start));
            }
            start = end.saturating_add(1);
        }
        None
    };
    let edit_end = old_len.saturating_sub(s);
    let ((first, first_start), (last, last_start)) = (paragraph_of(p)?, paragraph_of(edit_end)?);
    let breaks = last.checked_sub(first).filter(|breaks| *breaks > 0 && new.len().checked_add(*breaks) == Some(old.len()))?;
    let from = places.iter().position(|at| at.paragraph == first && Some(at.to) == length(old, first))?;
    let to = places.iter().position(|at| at.paragraph == last && at.from == 0)?;
    let (begins, ends) = (places.get(from)?, places.get(to)?);
    let (start, end) = (first_start.checked_add(begins.from)?, last_start.checked_add(ends.to)?);
    let parts = links.get(from..=to)?;
    let characters = places.get(from..=to)?.iter().fold(breaks, |sum, at| sum.saturating_add(at.to.saturating_sub(at.from)));
    let is_one_link = parts.windows(2).all(|pair| matches!(pair, [one, next] if name_of(one) == name_of(next)));
    if !is_one_link || start > p || end < edit_end || end.checked_sub(start) != Some(characters) {
        return None;
    }
    let after_it = length(old, last)?.checked_sub(ends.to)?;
    let whole = LinkPlace { paragraph: first, from: begins.from, to: length(new, first)?.checked_sub(after_it)? };
    (whole.from < whole.to).then_some((from..=to, whole))
}

/// The characters of the paragraphs `block` of a text.
fn texts<'t>(text: &'t [View], block: &[usize]) -> Vec<&'t str> {
    block.iter().filter_map(|at| text.get(*at)).map(|view| view.chars.as_str()).collect()
}

/// The links in order, with the parts of one that touch made one again: the line break that divided it was taken out.
fn joined(links: Vec<TextLink>) -> Vec<TextLink> {
    let mut out: Vec<TextLink> = Vec::with_capacity(links.len());
    for link in links {
        match out.last_mut() {
            Some(last) if name_of(last) == name_of(&link) && (last.at.paragraph, last.at.to) == (link.at.paragraph, link.at.from) => {
                last.at.to = link.at.to;
            }
            _ => out.push(link),
        }
    }
    out
}

/// `standing`, with the links `read` of the paragraphs that are again as the file had them, but for one that has a place already and those of a paragraph in which a link stands that it was not read
/// with there.
fn with_those_read(mut standing: Vec<TextLink>, read: &[TextLink]) -> Vec<TextLink> {
    let placed: HashSet<LinkName> = standing.iter().map(name_of).collect();
    let as_read: HashSet<(LinkName, usize, usize)> = read.iter().map(|link| (name_of(link), link.at.paragraph, link.at.from)).collect();
    let others: HashSet<usize> =
        standing.iter().filter(|link| !as_read.contains(&(name_of(link), link.at.paragraph, link.at.from))).map(|link| link.at.paragraph).collect();
    let back: Vec<TextLink> = read.iter().filter(|link| !placed.contains(&name_of(link)) && !others.contains(&link.at.paragraph)).cloned().collect();
    if back.is_empty() {
        return standing;
    }
    standing.extend(back);
    in_order(standing)
}

fn name_of(link: &TextLink) -> LinkName {
    (link.paragraph, link.run)
}

fn place_of(link: &TextLink) -> Option<OdfLinkPlace> {
    let number = |n: usize| u32::try_from(n).ok();
    let TextLink { paragraph, run, at, element: _, held: _ } = link;
    Some(OdfLinkPlace { paragraph: number(*paragraph)?, run: number(*run)?, at: number(at.paragraph)?, from: number(at.from)?, to: number(at.to)? })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/links/after/tests.rs"]
mod tests;
