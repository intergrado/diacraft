//! Which `draw:image` of a picture frame holds the shape's words, and the other images that held the same ones when the file was read. **One place chooses the image**: the reader
//! takes the words from it, the save writes them into it, and the check of the made file reads them from it. The image looked at first is the one another program shows: the picture shown, unless that
//! is shown in place of an SVG that is not drawn, which then comes first.

use std::borrow::Cow;

use diacraft_doc::{RawAttrs, RawElement, RawNode, Text};

use crate::ext::fingerprint::{plain_of, text_fp};

/// The attribute, of no namespace, on a kept `draw:image` that held the same words as the shape when the file was read, with the fingerprint of those words. A save writes the image with its own
/// paragraphs while the shape's words are the same, and with the shape's in their place when they are not. No file holds the attribute.
const SAME_WORDS: &str = "diacraft-same-words";

/// The attribute, of no namespace, on the kept `draw:image` that comes first for the words though another picture is shown: an SVG that is not drawn. It says what the picture shown held
/// ([`ShownWords`]), and no file holds it.
const WORDS_FIRST: &str = "diacraft-words-first";

/// The fields whose element is words though it may hold no characters.
pub(crate) const FIELDS: [&str; 5] = ["date", "file-name", "page-count", "page-number", "time"];

/// What the picture shown held, where another image of its frame comes first for the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShownWords {
    /// No words.
    None,
    /// The shape's words.
    Same,
    /// Words that are not the shape's.
    Other,
}

impl ShownWords {
    const ALL: [(ShownWords, &'static str); 3] = [(ShownWords::None, "none"), (ShownWords::Same, "same"), (ShownWords::Other, "other")];
}

/// The image whose words are the shape's: `first`, the one another program shows, when it holds words, else the first of `images` that does.
pub(crate) fn holding<T: Copy>(first: T, images: impl IntoIterator<Item = T>, mut holds: impl FnMut(T) -> bool) -> Option<T> {
    if holds(first) { Some(first) } else { images.into_iter().find(|&image| holds(image)) }
}

/// The fingerprint of the words of `text`, as the mark of a kept image holds it.
pub(crate) fn words_mark(text: Option<&Text>) -> String {
    text_fp(&text.map(plain_of).unwrap_or_default()).text()
}

/// Says on the kept `image` that it held the shape's words, whose mark is `words`. A mark that the file itself holds says nothing.
pub(crate) fn mark_same_words(image: &mut RawElement, words: Option<&str>) {
    if held_same_words(image) {
        image.attrs = without_mark(&image.attrs);
    }
    if let Some(words) = words {
        image.attrs.push(SAME_WORDS, words);
    }
}

/// Says on the kept `image` whether it comes first for the words, and with it what the picture shown held (`first`). A mark that the file itself holds says nothing.
pub(crate) fn mark_words_first(image: &mut RawElement, first: Option<ShownWords>) {
    if words_first(image).is_some() {
        image.attrs = RawAttrs::from_pairs(image.attrs.iter().filter(|(name, _)| *name != WORDS_FIRST));
    }
    if let Some((_, said)) = first.and_then(|held| ShownWords::ALL.into_iter().find(|(one, _)| *one == held)) {
        image.attrs.push(WORDS_FIRST, said);
    }
}

/// What the picture shown held, when the kept `image` comes first for the words.
pub(crate) fn words_first(image: &RawElement) -> Option<ShownWords> {
    let said = image.attrs.get(WORDS_FIRST)?;
    // (A value of no kind is one that a file holds: it is taken off as any other.)
    Some(ShownWords::ALL.into_iter().find(|(_, word)| *word == said).map_or(ShownWords::None, |(held, _)| held))
}

/// Whether the kept `image` held the shape's words.
pub(crate) fn held_same_words(image: &RawElement) -> bool {
    image.attrs.get(SAME_WORDS).is_some()
}

/// Whether the kept `image` held words of the shape that are not `text`, its words now.
pub(crate) fn words_changed(image: &RawElement, text: Option<&Text>) -> bool {
    image.attrs.get(SAME_WORDS).is_some_and(|held| held != words_mark(text))
}

/// Whether a new frame writes the shape's words, `text`, in the kept `image` in the place of its paragraphs: it held them and they are others now, or it comes first for the words though another
/// picture is shown, and holds none of its own.
pub(crate) fn takes_words(image: &RawElement, text: Option<&Text>) -> bool {
    words_changed(image, text) || (words_first(image).is_some() && (held_same_words(image) || !kept_holds_words(image)))
}

/// The kept `image` as a file holds it: without the marks, and, when the shape's words are to take their place (`replaced`), without its paragraphs.
pub(crate) fn for_file(image: &RawElement, replaced: bool) -> Cow<'_, RawElement> {
    if !held_same_words(image) && words_first(image).is_none() {
        Cow::Borrowed(image)
    } else if replaced {
        Cow::Owned(without_words(image))
    } else {
        Cow::Owned(RawElement { attrs: without_mark(&image.attrs), ..image.clone() })
    }
}

/// Whether `a` and `b` are one kept image but for the words that it held: a save writes the shape's words in such an image, so that the file has other words than the model after it.
pub(crate) fn same_but_words(a: &RawNode, b: &RawNode) -> bool {
    let (RawNode::Element(a), RawNode::Element(b)) = (a, b) else { return false };
    (held_same_words(a) || held_same_words(b)) && without_words(a) == without_words(b)
}

fn without_words(image: &RawElement) -> RawElement {
    let mut made = RawElement { attrs: without_mark(&image.attrs), ..image.clone() };
    made.children.retain(|node| !matches!(node, RawNode::Element(el) if is_paragraph(&el.name)));
    made
}

fn without_mark(attrs: &RawAttrs) -> RawAttrs {
    RawAttrs::from_pairs(attrs.iter().filter(|(name, _)| *name != SAME_WORDS && *name != WORDS_FIRST))
}

/// Whether the element of this name is a paragraph or a list of them.
pub(crate) fn is_paragraph(name: &str) -> bool {
    matches!(local(name), "p" | "h" | "list")
}

/// Whether a paragraph of the kept `image` holds a character that is seen, or a field.
pub(crate) fn kept_holds_words(image: &RawElement) -> bool {
    let mut stack: Vec<&RawElement> = image
        .children
        .iter()
        .filter_map(|node| match node {
            RawNode::Element(el) if is_paragraph(&el.name) => Some(el),
            _ => None,
        })
        .collect();
    while let Some(here) = stack.pop() {
        if FIELDS.contains(&local(&here.name)) {
            return true;
        }
        for node in &here.children {
            match node {
                RawNode::Element(child) => stack.push(child),
                RawNode::Text(text) if text.chars().any(|c| !c.is_whitespace()) => return true,
                _ => {}
            }
        }
    }
    false
}

/// The local name of a name with a prefix.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}
