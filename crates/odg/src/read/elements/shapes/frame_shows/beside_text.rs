//! What stands in the element that holds a shape's text and is no paragraph of it: the attributes of a frame's `draw:text-box`, and the children among the paragraphs.

use diacraft_container::xml::El;
use diacraft_doc::{Kept, Passthrough, Placed, RawElement, RawNode, Shape, count_read_here, local_name};
use diacraft_sort::SharedSort as _;

use super::super::super::text;
use super::keep_attributes;
use crate::error::OdgError;
use crate::ext::payload::Tier2;
use crate::read::Reader;
use crate::read::elements::shapes::{element_cost, kept_word, raw_element_in};
use crate::read::values::names::{Names, Ns};

/// What the `draw:text-box` a frame shows holds besides its paragraphs: its attributes, and its other children, each after as many paragraphs of the text as stood before
/// it. They are the text's own ([`put_on_text`]).
///
/// **A box with no characters has no text of the model to hold them**: it is kept whole among the markup of the frame, in `passthrough`, unless it says nothing. No other text box of the frame has the
/// place 0 there, since a frame shows the first it holds.
pub(super) fn keep_box<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    text_box: &'t El,
    read: &text::TextOut<'t>,
    passthrough: &mut Passthrough,
) -> Result<Kept, OdgError> {
    let attrs = names.attrs(text_box);
    r.saw_attrs(attrs.len());
    let raw = keep_attributes(r, names, &attrs, false)?;
    if read.text.is_some() {
        // A list with no paragraph in it is the text's: it is held, and is not counted among what the text does not say.
        for &(_, child) in &read.others {
            let mark = names.enter(child);
            if !text::is_text(names, child) {
                r.keep("text_box_child");
            }
            names.leave(mark);
        }
        return Ok(Kept { raw, kept: made(r, names, read.others.iter())? });
    }
    let mut says = !raw.is_empty();
    for child in text_box.elements() {
        let mark = names.enter(child);
        if !text::is_text(names, child) {
            r.keep("text_box_child");
            says = true;
        } else if !is_bare(names, child) {
            r.keep("empty_text_markup");
            says = true;
        }
        names.leave(mark);
    }
    if says {
        r.take_items(element_cost(text_box))?;
        passthrough.push(0, RawNode::Element(raw_element_in(r, names, text_box)?));
    }
    Ok(Kept::default())
}

/// The children of a shape's own element that stand **among its paragraphs** (a section, another program's element) and are none of them nor of the children the standard puts before a text or after
/// it, each after as many paragraphs as stood before it: the text's own, as those of a box are. One that stands after the last paragraph is the shape's, as every other child is. Before the first,
/// where the shape's own children stand, only an element of a text's own kind (a section, a table) is the text's; a list that holds no paragraph is the text's wherever it stands. With them, the elements they are made of, in order, for
/// [`super::keep_children`] to pass by.
pub(super) fn keep_among<'t>(r: &mut Reader, names: &mut Names<'t>, read: &text::TextOut<'t>) -> Result<(Kept, Vec<&'t El>), OdgError> {
    let paragraphs = u32::try_from(read.odf.len()).unwrap_or(u32::MAX);
    let mut found: Vec<(u32, &'t El)> = Vec::new();
    for &(before, child) in &read.others {
        let mark = names.enter(child);
        let (word, list, flows) =
            (kept_word(names, child, false), text::is_text(names, child), matches!(names.element(child).0, Ns::Text | Ns::Table));
        names.leave(mark);
        let among = before < paragraphs && (before > 0 || flows);
        if list || (word == "shape_child" && among) {
            if !list {
                r.keep(word);
            }
            r.take_items(1)?;
            found.push((before, child));
        }
    }
    let kept = made(r, names, found.iter())?;
    Ok((Kept { kept, ..Kept::default() }, found.into_iter().map(|(_, child)| child).collect()))
}

/// The lists among the words of a picture's `draw:image` that hold no paragraph, each after as many paragraphs as stood before it: the text's own. Its other children are the image's
/// ([`super::image_words::keep_in_image`]).
pub(super) fn keep_lists<'t>(r: &mut Reader, names: &mut Names<'t>, read: &text::TextOut<'t>) -> Result<Kept, OdgError> {
    let mut lists: Vec<(u32, &'t El)> = Vec::new();
    for &(before, child) in &read.others {
        let mark = names.enter(child);
        if text::is_text(names, child) {
            lists.push((before, child));
        }
        names.leave(mark);
    }
    Ok(Kept { kept: made(r, names, lists.iter())?, ..Kept::default() })
}

/// What DiaCraft's data carries of the element that a custom shape stands in for goes back beside the markup kept of it, on the shape (`Tier2::markup`). Gives **the box of what stood among the
/// paragraphs of a custom shape's text**, which goes to the text ([`put_on_text`]): a `draw:text-box` that begins with a count of paragraphs. A box that begins with none is what a frame held, and stays
/// the shape's.
pub(super) fn put_back_markup(tier2: &mut Tier2, kept: &mut Kept) -> Option<RawElement> {
    let mut markup = tier2.markup.take()?;
    for (name, value) in markup.raw.iter() {
        kept.raw.push(name, value);
    }
    let of_a_text = |el: &RawElement| local_name(&el.name) == "text-box" && el.children.first().is_some_and(|first| count_read_here(first).is_some());
    let mut found = None;
    for Placed { after, node } in std::mem::take(markup.kept.nodes_mut()) {
        match node {
            RawNode::Element(el) if found.is_none() && of_a_text(&el) => found = Some(el),
            node => kept.kept.push(after, node),
        }
    }
    found
}

/// The children of a box of [`put_back_markup`], each after as many paragraphs as the counts before it say.
fn placed_by_counts(children: Vec<RawNode>) -> Vec<Placed> {
    let mut after = 0u32;
    let mut placed = Vec::with_capacity(children.len());
    for node in children {
        match count_read_here(&node) {
            Some(count) => after = after.saturating_add(u32::try_from(count).unwrap_or(u32::MAX)),
            None => placed.push(Placed { after, node }),
        }
    }
    placed
}

/// Puts what stands beside the paragraphs of `shape`'s text on the text: `beside`, which the markup has there, and what the box `carried` in DiaCraft's data holds ([`put_back_markup`]), which comes
/// first of the two at one place. **A shape whose words were taken out has no text to hold what was carried**, and keeps it as it keeps what a frame held.
pub(super) fn put_on_text(shape: &mut Shape, mut beside: Kept, carried: Option<RawElement>) {
    if let Some(RawElement { name, attrs, children }) = carried {
        let mut placed = placed_by_counts(children);
        if shape.text.is_some() {
            // (The element of a custom shape gives its text no attribute.)
            if beside.raw.is_empty() {
                beside.raw = attrs;
            }
            placed.extend(std::mem::take(beside.kept.nodes_mut()));
            placed.shared_sort_by_key(|placed| placed.after);
            beside.kept = Passthrough::from_nodes(placed);
        } else {
            let own = &mut shape.ext.make_mut().odf.kept.kept;
            if !attrs.is_empty() {
                own.push(0, RawNode::Element(RawElement { name, attrs, children: Vec::new() }));
            }
            for Placed { after, node } in placed {
                own.push(after, node);
            }
        }
    }
    if beside.raw.is_empty() && beside.kept.is_empty() {
        return;
    }
    if let Some(text) = shape.text.as_mut() {
        std::sync::Arc::make_mut(text).ext.make_mut().odf.kept = beside;
    }
}

/// Whether a bare `text:p` (no attribute, nothing in it) is among the children of `container`.
pub(super) fn holds_bare_paragraph<'t>(names: &mut Names<'t>, container: &'t El) -> bool {
    container.elements().any(|child| {
        let mark = names.enter(child);
        let bare = is_bare(names, child);
        names.leave(mark);
        bare
    })
}

/// Whether `child` is a `text:p` with no attribute and no element in it: all an empty text says.
pub(super) fn is_bare<'t>(names: &Names<'t>, child: &'t El) -> bool {
    names.is(child, Ns::Text, "p") && child.attrs.is_empty() && child.elements().next().is_none()
}

/// The elements `found` as the model keeps them, each charged before it is made.
fn made<'e, 't: 'e>(r: &mut Reader, names: &Names<'t>, found: impl Iterator<Item = &'e (u32, &'t El)>) -> Result<Passthrough, OdgError> {
    let mut kept = Passthrough::new();
    for (before, child) in found {
        r.take_items(element_cost(child))?;
        kept.push(*before, RawNode::Element(raw_element_in(r, names, child)?));
    }
    Ok(kept)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/beside_text/tests.rs"]
mod tests;
