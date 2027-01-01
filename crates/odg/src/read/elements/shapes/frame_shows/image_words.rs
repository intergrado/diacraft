//! The words inside the `draw:image` of a picture frame: the shape's own where DiaCraft's data on the frame says so, and the markup of another program elsewhere.

use diacraft_container::xml::{El, Node};
use diacraft_doc::{ForeignData, RawNode};

use super::{element_cost, raw_element_in};
use crate::error::OdgError;
use crate::ext::names::{WORDS, WORDS_IMAGE, WORDS_NONE};
use crate::ext::words_image::{self, FIELDS, ShownWords};
use crate::read::Reader;
use crate::read::elements::text;
use crate::read::values::names::{Names, Ns};

/// Whether a paragraph or a list of `image` holds a character that is seen, or a field: words that another program draws over the picture. LibreOffice writes an empty `text:p` in every image.
pub(super) fn holds_words<'t>(names: &mut Names<'t>, image: &'t El) -> bool {
    image.elements().any(|child| {
        let mark = names.enter(child);
        let is_text = text::is_text(names, child);
        names.leave(mark);
        is_text && says_words(child)
    })
}

/// The `draw:image` whose words are the shape's, chosen as the save chooses it ([`words_image::holding`]): `first`, the one another program shows, when it holds words, else the first `draw:image` of
/// the frame that does.
pub(super) fn words_image<'t>(names: &mut Names<'t>, frame: &'t El, first: &'t El) -> Option<&'t El> {
    words_image::holding(first, frame.elements(), |child| {
        let mark = names.enter(child);
        let has_words = names.is(child, Ns::Draw, "image") && holds_words(names, child);
        names.leave(mark);
        has_words
    })
}

/// The `draw:image`s of `frame` beside `shown` that hold the same words as `words`, which were the shape's too: a save makes its edit in each.
pub(super) fn with_the_same_words<'t>(names: &mut Names<'t>, frame: &'t El, shown: &'t El, words: &'t El) -> Vec<&'t El> {
    let held = paragraphs_of(words);
    frame
        .elements()
        .filter(|child| !std::ptr::eq(*child, shown))
        .filter(|child| {
            let mark = names.enter(child);
            let is_image = names.is(child, Ns::Draw, "image");
            names.leave(mark);
            is_image && paragraphs_of(child) == held
        })
        .collect()
}

/// What the picture shown holds beside the shape's words, which stand in `words`. Its namespaces are in scope.
pub(super) fn shown_words<'t>(names: &mut Names<'t>, shown: &'t El, words: Option<&'t El>) -> ShownWords {
    if !holds_words(names, shown) {
        ShownWords::None
    } else if words.is_some_and(|words| std::ptr::eq(words, shown) || paragraphs_of(words) == paragraphs_of(shown)) {
        ShownWords::Same
    } else {
        ShownWords::Other
    }
}

/// What each paragraph of `image` holds, in order, without the formatting of its characters: two images hold the same words when these are the same.
fn paragraphs_of(image: &El) -> Vec<String> {
    let local = |el: &El| el.name.rsplit_once(':').map_or(el.name.as_str(), |(_, local)| local).to_owned();
    let mut found = Vec::new();
    let mut lists: Vec<&El> = image.elements().filter(|child| words_image::is_paragraph(&child.name)).collect();
    lists.reverse();
    while let Some(here) = lists.pop() {
        if matches!(local(here).as_str(), "p" | "h") {
            let mut text = String::new();
            let mut stack: Vec<&Node> = here.children.iter().rev().collect();
            while let Some(node) = stack.pop() {
                match node {
                    Node::Text(t) | Node::CData(t) => text.push_str(t),
                    Node::El(child) => {
                        // (A span and a link are the look of the words; any other element stands for something of its own.)
                        if !matches!(local(child).as_str(), "span" | "a") {
                            text.push('\u{1}');
                            text.push_str(&local(child));
                            child.attrs.iter().filter(|(name, _)| name.ends_with(":c")).for_each(|(_, count)| text.push_str(count));
                        }
                        stack.extend(child.children.iter().rev());
                    }
                    _ => {}
                }
            }
            found.push(text);
        } else {
            let at = lists.len();
            lists.extend(here.elements());
            if let Some(added) = lists.get_mut(at..) {
                added.reverse();
            }
        }
    }
    found
}

/// Whether `el` or an element in it holds a character that is not white space, or is a field.
fn says_words(el: &El) -> bool {
    let mut stack = vec![el];
    while let Some(here) = stack.pop() {
        if FIELDS.contains(&here.name.rsplit_once(':').map_or(here.name.as_str(), |(_, local)| local)) {
            return true;
        }
        for node in &here.children {
            match node {
                Node::El(child) => stack.push(child),
                Node::Text(t) | Node::CData(t) if t.chars().any(|c| !c.is_whitespace()) => return true,
                _ => {}
            }
        }
    }
    false
}

/// Whether the attributes of DiaCraft's data on the style of a frame say that the shape has no words, though an image of its frame holds some.
pub(super) fn says_none(pairs: &[(String, String)]) -> bool {
    pairs.iter().any(|(local, value)| local == WORDS && value == WORDS_NONE)
}

/// Whether the attributes of DiaCraft's data on the style of a frame say that the words of its image are the shape's.
pub(super) fn are_the_shapes(pairs: &[(String, String)]) -> bool {
    pairs.iter().any(|(local, value)| local == WORDS && value == WORDS_IMAGE)
}

/// **What a picture frame's `draw:image` holds besides its picture**: its paragraphs, the words LibreOffice draws on a picture, and another program's elements. They
/// are kept whole on the picture's foreign data, in order, for a model writer to write back inside the `draw:image` they were in, **when one of them says anything**: LibreOffice writes an empty
/// `text:p` in every image, and an image of empty paragraphs keeps nothing. Each is charged by its nodes before it is kept. With `own_words` the paragraphs are the shape's text, which is read as any
/// text is, and are not kept here.
pub(super) fn keep_in_image<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    image: &'t El,
    foreign: &mut ForeignData,
    own_words: bool,
) -> Result<(), OdgError> {
    let mut found: Vec<(&'static str, &'t El)> = Vec::new();
    let mut says = false;
    for child in image.elements() {
        let mark = names.enter(child);
        let is_text = text::is_text(names, child);
        if !names.is(child, Ns::Office, "binary-data") && !(own_words && is_text) {
            says |= !(is_text && child.attrs.is_empty() && child.children.is_empty());
            found.push((if is_text { "picture_text" } else { "frame_image_child" }, child));
        }
        names.leave(mark);
    }
    for (word, child) in found.into_iter().filter(|_| says) {
        r.keep(word);
        r.take_items(element_cost(child))?;
        let made = raw_element_in(r, names, child)?;
        foreign.ext.make_mut().odf.kept.push(0, RawNode::Element(made));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/image_words/tests.rs"]
mod tests;
