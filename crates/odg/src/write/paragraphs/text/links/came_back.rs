//! The links that the text to write has and the file has no more (item 7): a save took their tags out with their words, and an undo brought the words back. Their
//! tags are made of the elements that the drawing has kept, with every attribute that these had.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{RawAttrs, RawElement};

use super::super::super::zero::links::{Bound, LinkEnd, LinkPlace, TextLink};
use super::super::super::zero::{Landed, MEMORY_WORDS, Target, Zero};
use super::note_lost;
use crate::read::kept::odfdoc::OTHER;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::MOST_KEPT_PER_SHAPE;
use crate::write::markup::kept::{declared_by, element_text, free_prefixes};
use crate::write::model::bounded_element;
use crate::write::splice::WORDS_XML_CHAR;
use crate::write::{WriteError, WriteWork};

/// The links of a text that its file has no more, in the order they stand in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::write::paragraphs::text) struct CameBack(Vec<Part>);

/// A link, or one part of a link that a line break divides.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    at: LinkPlace,
    /// Another part of the link stands before this one.
    again: bool,
    element: Arc<RawElement>,
}

impl CameBack {
    /// Those of `links`, which are in order, that `is_gone` says the file has no more.
    pub(in crate::write::paragraphs::text) fn of(links: &[TextLink], is_gone: impl Fn(&TextLink) -> bool) -> CameBack {
        let mut begun: HashSet<(usize, usize)> = HashSet::new();
        let mut part = |link: &TextLink| Part { at: link.at, again: !begun.insert((link.paragraph, link.run)), element: Arc::clone(&link.element) };
        let parts = links.iter().filter(|link| is_gone(link)).map(&mut part);
        CameBack(parts.collect())
    }

    pub(in crate::write::paragraphs::text) fn any(&self) -> bool {
        !self.0.is_empty()
    }

    pub(in crate::write::paragraphs::text) fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether one stands in the paragraph `paragraph` of the text to write.
    pub(in crate::write::paragraphs::text) fn stand_in(&self, paragraph: usize) -> bool {
        self.0.binary_search_by_key(&paragraph, |part| part.at.paragraph).is_ok()
    }

    /// Adds the two tags of each that stands in one of the paragraphs `made` to `landed`. They stand after the marks of the file at the same character.
    pub(in crate::write::paragraphs::text) fn land(&self, made: impl Fn(usize) -> bool, landed: &mut Vec<Landed>) -> Result<(), &'static str> {
        let after_all = usize::MAX.saturating_sub(self.0.len().saturating_mul(2));
        for (number, part) in self.0.iter().enumerate().filter(|(_, part)| made(part.at.paragraph)) {
            landed.try_reserve(2).map_err(|_| MEMORY_WORDS)?;
            let link = after_all.saturating_add(number.saturating_mul(2));
            for (closes, at) in [(false, part.at.from), (true, part.at.to)] {
                let end = LinkEnd { link, closes, again: part.again, bound: Bound::Anywhere };
                let zero = Zero {
                    at,
                    seq: link.saturating_add(usize::from(closes)),
                    link: Some(end),
                    back: Some(Arc::clone(&part.element)),
                    ..Zero::default()
                };
                landed.push(Landed { target: Target::New(part.at.paragraph), zero });
            }
        }
        Ok(())
    }

    /// The tags of those in the paragraph `paragraph`, for a text whose file has no other.
    pub(in crate::write::paragraphs::text) fn tags_in(&self, paragraph: usize) -> Result<Vec<Zero>, WriteError> {
        let mut landed = Vec::new();
        self.land(|made| made == paragraph, &mut landed).map_err(WriteError::Unsupported)?;
        Ok(landed.into_iter().map(|landed| landed.zero).collect())
    }
}

impl Editor<'_, '_> {
    /// One note for the shape `who` whose first text `lost` links that came back are left out of.
    pub(in crate::write) fn note_links_left(&mut self, lost: usize, who: (usize, u32)) -> Result<(), WriteError> {
        note_lost(self, lost, who)
    }
}

/// Takes the links that came back and that cannot be written out of `zeros`, the elements of one paragraph: one with more markup than a shape may keep, or with a prefix that nothing says the namespace
/// of. Gives how many.
pub(in crate::write::paragraphs::text) fn without_unwritable(ed: &mut Editor<'_, '_>, zeros: &mut Vec<Zero>) -> Result<usize, WriteError> {
    let mut left: Vec<usize> = Vec::new();
    for zero in zeros.iter() {
        if let (Some(element), Some(end)) = (&zero.back, zero.link.filter(|end| !end.closes))
            && !can_be_written(ed, element)?
        {
            left.push(end.link);
        }
    }
    zeros.retain(|zero| zero.back.is_none() || zero.link.is_none_or(|end| !left.contains(&end.link)));
    Ok(left.len())
}

fn can_be_written(ed: &mut Editor<'_, '_>, element: &RawElement) -> Result<bool, WriteError> {
    if !bounded_element(element, MOST_KEPT_PER_SHAPE) {
        return Ok(false);
    }
    let Some(free) = free_prefixes(&tag_alone(element, |_, _| true, ed.work)?) else { return Ok(false) };
    ed.work.charge_steps(free.steps)?;
    Ok(free.prefixes.iter().all(|prefix| ed.scopes.holder_binding(prefix).is_some()))
}

/// The tag `end` of the link whose element the drawing has kept as `element`. A prefix that the element does not declare stands for what it stands for on the element that holds the pages, and is declared
/// on the tag where the part binds it more than once.
pub(super) fn tag(ed: &mut Editor<'_, '_>, element: &RawElement, end: LinkEnd) -> Result<String, WriteError> {
    ed.work.charge_attribute(ed.limits)?;
    if end.closes {
        return Ok(format!("</{}>", element.name));
    }
    let scopes = &ed.scopes;
    let is_said =
        |name: &str, uri: &str| declared_by(name).is_some_and(|prefix| scopes.is_declared_once(prefix) && scopes.holder_binding(prefix) == Some(uri));
    let stays = |name: &str, value: &str| !(end.again && name == "xml:id") && !is_said(name, value);
    let made = tag_alone(element, stays, ed.work)?;
    let made = ed.with_names_that_lead(&made, OTHER)?.unwrap_or(made);
    let free = free_prefixes(&made).ok_or(WriteError::Unsupported(WORDS_XML_CHAR))?;
    ed.work.charge_steps(free.steps)?;
    let mut declare: Vec<(String, String)> = Vec::new();
    for prefix in free.prefixes.iter().filter(|prefix| !ed.scopes.is_declared_once(prefix)) {
        let uri = ed.scopes.holder_binding(prefix).ok_or(WriteError::Mismatch("a link whose namespaces are not known"))?;
        declare.push((prefix.clone(), uri.to_owned()));
    }
    let text = element_text(&made, &declare).ok_or(WriteError::Unsupported(WORDS_XML_CHAR))?;
    let open = text.strip_suffix("/>").ok_or(WriteError::Mismatch("the tag of a link that holds something"))?;
    Ok(format!("{open}>"))
}

/// `element` without what is in it, with the attributes that `stays` leaves it.
fn tag_alone(element: &RawElement, stays: impl Fn(&str, &str) -> bool, work: &mut WriteWork) -> Result<RawElement, WriteError> {
    work.charge_steps(element.attrs.len().saturating_add(1))?;
    let attrs = RawAttrs::from_pairs(element.attrs.iter().filter(|(name, value)| stays(name, value)));
    Ok(RawElement { name: Arc::clone(&element.name), attrs, children: Vec::new() })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/links/came_back/tests.rs"]
mod tests;
