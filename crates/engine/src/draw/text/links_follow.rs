//! The links of a text follow an edit of it: where each stands is settled in the edit's own step ([`diacraft_odg::links_after`]) and the drawing holds the answer, so that every save reads the same one.

use std::sync::Arc;

use diacraft_doc::{Document, Ext, OdfText, Owner, Shape, Text, TextPart};
use diacraft_odg::{link_of, links_after};

use crate::draw::changed_shapes::changed_shapes;
use crate::draw::shape_mut;
use crate::draw::sheet::changed_pages;

/// Settles where the links stand in the texts of `doc` that an edit changed, `before` being the drawing as the edit found it. **What the edit did not copy is not read**, and of what it did only the texts
/// that hold a link: a text is the same allocation in both when its shape was only moved. A shape that the edit made has its text from the command that made it.
pub(crate) fn follow(before: &Document, doc: &mut Document) {
    let mut settled: Vec<(u32, Vec<u32>, Ext<OdfText>)> = Vec::new();
    for id in changed_pages(before, doc) {
        let (Some(old), Some(new)) = (before.page(id), doc.page(id)) else { continue };
        let mut data = Vec::new();
        let refs = changed_shapes(&old.shapes, &new.shapes, Owner::Page(id), &mut |was, now| {
            let with_links = followed(was, now);
            let changes = with_links.is_some();
            data.extend(with_links);
            changes
        });
        settled.extend(refs.into_iter().zip(data).map(|(at, data)| (id, at.path, data)));
    }
    for (page, path, data) in settled {
        if let Some(text) = shape_mut(doc, page, &path).and_then(|shape| shape.text.as_mut()) {
            Arc::make_mut(text).ext = data;
        }
    }
}

/// The data that the text of the shape `now` is to hold once an edit made it of `was`; `None` where it holds that already.
fn followed(was: &Shape, now: &Shape) -> Option<Ext<OdfText>> {
    let (was, now) = (was.text.as_ref()?, now.text.as_ref()?);
    if Arc::ptr_eq(was, now) || !holds_a_link(&now.ext) {
        return None;
    }
    crate::tally::draw::linked_text_read();
    settled(was, now)
}

/// The data `ext` of a text once one of its ranges was replaced, which made the parts `now` of the parts `was`: for a change of several ranges, whose own places tell more than the two texts do.
pub(super) fn after_a_range(was: &[TextPart], now: &[TextPart], ext: Ext<OdfText>) -> Ext<OdfText> {
    let was = Text { parts: was.to_vec(), ext: ext.clone() };
    let now = Text { parts: now.to_vec(), ext };
    settled(&was, &now).unwrap_or(now.ext)
}

fn settled(was: &Text, now: &Text) -> Option<Ext<OdfText>> {
    let links = links_after(was, now, &mut 0);
    if now.ext.get().is_none_or(|data| data.odf.links == links) {
        return None;
    }
    let mut ext = now.ext.clone();
    ext.make_mut().odf.links = links;
    Some(ext)
}

/// Whether the markup beside a text has a link.
pub(super) fn holds_a_link(ext: &Ext<OdfText>) -> bool {
    ext.get().is_some_and(|data| data.odf.paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| link_of(run).is_some()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/text/links_follow/tests.rs"]
mod tests;
