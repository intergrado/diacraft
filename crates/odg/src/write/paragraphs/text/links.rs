//! The links of a paragraph's text (`text:a`): what an edit in place leaves alone, and what the tags of a link written again are.
//!
//! A link stays on its words. Where it stands in the new text the drawing says (`super::followed_links`), or else the rule of [`zero::links::place_links`]; here are the tags of the file. The start tag is copied byte for byte, and so it is put only
//! where the prefixes of its attributes are bound as they were ([`Bound`]).

pub(super) mod came_back;

use std::collections::{HashMap, HashSet};

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use super::super::runs::Step;
use super::super::zero::links::{Bound, LinkEnd, without_empty};
use super::super::zero::{self, Target, Zero};
use super::in_place_edit::Span;
use super::{ParaAt, Token, WORDS_ZERO_SCOPE, tag_end};
use crate::read::values::names::Ns;
use crate::write::elements::frame::Editor;
use crate::write::splice::attrs::TagEdit;
use crate::write::{SaveNote, WriteError, WriteWork};

/// The tags of the links of one paragraph, numbered as they are listed.
pub(super) struct Ends {
    /// Where the start tag of a link may be put, by the place of its token: the links that may be put anywhere are not in it.
    bound: HashMap<usize, Bound>,
    open: Option<LinkEnd>,
}

/// The prefixes in a start tag: those it declares, and those of its attributes that it does not.
struct Tag<'a> {
    declared: HashSet<&'a [u8]>,
    used: HashSet<&'a [u8]>,
}

impl Ends {
    /// The links among the `tokens` of the paragraph `at`, numbered `ix` in the file. The declarations in the paragraph are looked for only when it holds a link and a declaration.
    pub(super) fn of(bytes: &[u8], at: &ParaAt, ix: usize, tokens: &[Token], work: &mut WriteWork) -> Result<Ends, WriteError> {
        let mut ends = Ends { bound: HashMap::new(), open: None };
        if !tokens.iter().any(|t| matches!(t, Token::LinkOpen { .. })) {
            return Ok(ends);
        }
        let whole = bytes.get(at.open.0..at.close_start.max(at.open.1)).unwrap_or_default();
        work.zero_steps = work.zero_steps.saturating_add(whole.len() as u64);
        if !whole.windows(6).any(|name| name == b"xmlns:") {
            return Ok(ends);
        }
        let around = prefixes(bytes, at.open, work)?.declared;
        // The prefixes the spans open here declare, and how many of them declare each.
        let mut spans: Vec<Vec<&[u8]>> = Vec::new();
        let mut inside: HashMap<&[u8], usize> = HashMap::new();
        for (place, token) in tokens.iter().enumerate() {
            match token {
                Token::SpanOpen { at, .. } => {
                    let end = tag_end(bytes, *at).ok_or(WriteError::Mismatch("a span the writer cannot read"))?;
                    let declared: Vec<&[u8]> = prefixes(bytes, (*at, end), work)?.declared.into_iter().collect();
                    for prefix in &declared {
                        let many = inside.entry(*prefix).or_default();
                        *many = many.saturating_add(1);
                    }
                    spans.push(declared);
                }
                Token::SpanClose { .. } => {
                    for prefix in spans.pop().unwrap_or_default() {
                        if let Some(many) = inside.get_mut(prefix) {
                            *many = many.saturating_sub(1);
                        }
                    }
                }
                Token::LinkOpen { bytes: tag } => {
                    let used = prefixes(bytes, *tag, work)?.used;
                    if used.iter().any(|prefix| inside.get(prefix).is_some_and(|many| *many > 0)) {
                        ends.bound.insert(place, Bound::Nowhere);
                    } else if used.iter().any(|prefix| around.contains(prefix)) {
                        ends.bound.insert(place, Bound::Paragraph(ix));
                    }
                }
                _ => {}
            }
        }
        Ok(ends)
    }

    /// What the token `token`, at `place` among the paragraph's and `seq` among the elements of the text, is of a link: `None` for one that is no tag of a link. The tokens come in order.
    pub(super) fn next(&mut self, token: Option<&Token>, place: usize, seq: usize) -> Option<LinkEnd> {
        match token? {
            Token::LinkOpen { .. } => {
                let bound = self.bound.get(&place).copied().unwrap_or(Bound::Anywhere);
                self.open = Some(LinkEnd { link: seq, closes: false, again: false, bound });
                self.open
            }
            Token::LinkClose { .. } => self.open.take().map(|open| LinkEnd { closes: true, ..open }),
            _ => None,
        }
    }
}

/// The prefixes of the start tag at `open`.
fn prefixes<'a>(bytes: &'a [u8], open: (usize, usize), work: &mut WriteWork) -> Result<Tag<'a>, WriteError> {
    work.charge_attribute_bytes(open.1.saturating_sub(open.0))?;
    let mut attributes: Vec<AttrSpan> = Vec::new();
    tag_attributes(bytes, open.0, open.1, &mut attributes).ok_or(WriteError::Mismatch("a tag of a paragraph the writer cannot read"))?;
    let mut tag = Tag { declared: HashSet::new(), used: HashSet::new() };
    for attribute in &attributes {
        let name = bytes.get(attribute.name.0..attribute.name.1).unwrap_or_default();
        let Some(colon) = name.iter().position(|b| *b == b':') else { continue };
        let (prefix, local) = (name.get(..colon).unwrap_or_default(), name.get(colon.saturating_add(1)..).unwrap_or_default());
        match prefix {
            b"xmlns" => tag.declared.insert(local),
            b"xml" => false,
            _ => tag.used.insert(prefix),
        };
    }
    let Tag { declared, used } = &mut tag;
    used.retain(|prefix| !declared.contains(prefix));
    Ok(tag)
}

/// Whether the edit `span` of the characters of the text at `token` leaves each link of the paragraph where the placing rule puts it, `old` and `new` being the paragraph's characters: what is put in at
/// an edge of the link the text is in goes outside it, and a link whose characters all go is looked for by its words. An edit that does not is no edit in place.
pub(super) fn stays_in_place(tokens: &[Token], token: usize, span: &Span, (old, new): (&str, &str)) -> bool {
    let Some((from, to)) = link_round(tokens, token) else { return true };
    if span.from < span.to {
        return span.from > from || span.to < to;
    }
    let put = span.with.chars().count();
    let inside = span.from.saturating_sub(from);
    // (What was typed at the link's start is told from what was typed further in only where the two read differently.)
    let reads_as_before_it = || old.chars().skip(from).take(inside).eq(new.chars().skip(from.saturating_add(put)).take(inside));
    span.from > from && span.from < to && !reads_as_before_it()
}

/// The characters from which and before which the link round the text at `token` stands, when one does. Each text of the paragraph reads one character for each it holds.
pub(super) fn link_round(tokens: &[Token], token: usize) -> Option<(usize, usize)> {
    let (mut at, mut open) = (0usize, None);
    for (place, t) in tokens.iter().enumerate() {
        match t {
            Token::LinkOpen { .. } => open = Some(at),
            Token::LinkClose { .. } if place > token => return open.map(|from| (from, at)),
            Token::LinkClose { .. } => open = None,
            Token::Text { chars, .. } | Token::Field { chars, .. } => at = at.saturating_add(chars.len()),
            Token::Element(space) => at = at.saturating_add(space.len()),
            Token::SpanOpen { .. } | Token::SpanClose { .. } | Token::Mark { .. } => {}
        }
        if place >= token && open.is_none() {
            return None;
        }
    }
    None
}

/// Makes the links among the elements `incoming` of each paragraph ones that can be written there: in order and none round no character, and none where a prefix of its start tag is bound otherwise, which is
/// refused in words. Gives how many links go because no character is left to them, or because what the drawing has kept of one cannot be written.
pub(super) fn settle(ed: &mut Editor<'_, '_>, incoming: &mut HashMap<Target, Vec<Zero>>, steps: &[Step]) -> Result<usize, WriteError> {
    let mut gone = 0usize;
    // The paragraph of the file that each paragraph written whole was: made once, when a link asks.
    let mut was: Option<HashMap<usize, usize>> = None;
    for (target, zeros) in incoming.iter_mut().filter(|(_, zeros)| zeros.iter().any(|z| z.link.is_some())) {
        gone = gone.saturating_add(came_back::without_unwritable(ed, zeros)?);
        zero::arrange(zeros, usize::MAX);
        gone = gone.saturating_add(without_empty(zeros));
        for bound in zeros.iter().filter_map(|z| z.link).map(|end| end.bound) {
            let fits = match (bound, target) {
                (Bound::Anywhere, _) => true,
                (Bound::Paragraph(ix), Target::New(new)) => {
                    let was = was.get_or_insert_with(|| {
                        steps.iter().filter_map(|step| if let Step::Edit { old, new } = *step { Some((new, old)) } else { None }).collect()
                    });
                    was.get(new) == Some(&ix)
                }
                _ => false,
            };
            if !fits {
                return Err(WriteError::Unsupported(WORDS_ZERO_SCOPE));
            }
        }
    }
    Ok(gone)
}

/// One note for the shape `who` whose text `lost` links have no place in.
pub(super) fn note_lost(ed: &mut Editor<'_, '_>, lost: usize, who: (usize, u32)) -> Result<(), WriteError> {
    if lost > 0 {
        ed.notes.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the notes of a save", max: 0 })?;
        ed.notes.push(SaveNote::TextLinksLeftOut { page: who.0, shape: who.1, links: lost });
    }
    Ok(())
}

/// Counts the styles that the start tag `z` of a link names as named still (its paragraph is written again, and they went with it), and gives the tag as it is written where that is not as the file has
/// it: without its `xml:id` where a link was divided and this is not its first part, and made anew where the file has it no more.
pub(super) fn tag_as_written(ed: &mut Editor<'_, '_>, z: &Zero) -> Result<Option<String>, WriteError> {
    if let (Some(element), Some(end)) = (&z.back, z.link) {
        return came_back::tag(ed, element, end).map(Some);
    }
    let Some(end) = z.link.filter(|end| !end.closes) else { return Ok(None) };
    if let Some(book) = ed.book.as_mut() {
        book.unit_kept(z.bytes.0, z.bytes.1, ed.work);
    }
    if !end.again {
        return Ok(None);
    }
    let tag = TagEdit::untracked(ed.bytes, z.bytes, z.scope, ed.work)?;
    let id = tag.find(&mut ed.scopes, Ns::Xml, "id", ed.work);
    tag.without(id.as_slice()).map(Some).ok_or(WriteError::Mismatch("a link whose start tag is not text"))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/links/tests.rs"]
mod tests;
