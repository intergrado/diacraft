//! The words of a picture. A frame's `draw:image` holds them: LibreOffice draws the paragraphs it finds there over the picture, and keeps them. DiaCraft's data on the frame says
//! that they are the shape's own (`words="image"`), so the words another program put in a picture stay that program's markup.
//!
//! **An object frame has no such place** (a chart, a table, an embedded file): it keeps its words in DiaCraft's data and the save says so. One of the file whose words changed is written anew for it.

pub(crate) use diacraft_doc::package::is_object_frame;
use diacraft_doc::{RawElement, RawNode, Shape, ShapeType, TextPart};

use super::frame::Editor;
use super::shapes::picture_text::linked::shows_picture;
use crate::ext::words_image::{self, FIELDS, ShownWords};
use crate::write::WriteError;
use crate::write::markup::scan::{ChildKind, Kid, Scan, ScanShape};
use crate::write::paragraphs::text::{Retexted, TextEdit, reads_as};
use crate::write::paragraphs::zero::Expect;

/// The words of the refusal of a text put on an object frame of the file (or on a foreign shape that shows no picture).
pub(crate) const WORDS_OBJECT_FRAME: &str =
    "a text on an object frame (the file has no place for the words of an embedded object, and the reader reads none from it)";

/// The words of the refusal of a text on a picture that holds the words of another program.
pub(crate) const WORDS_TAKEN: &str =
    "a text on a picture whose image holds words another program wrote (the file has one place for the words of a picture, and they would be lost)";

/// The words of the refusal of a picture that is taken away or exchanged and holds the words of another program.
pub(crate) const WORDS_TAKEN_WITH_PICTURE: &str = "a picture taken off its shape, or another put in its place, whose image holds words another program wrote (DiaCraft does not show them, and they would be lost)";

/// Where the words of a picture go in the file.
pub(crate) struct WordsImages {
    /// The `draw:image` that the words are written into, and read back from: its place in the kids of the shape.
    pub chosen: usize,
    /// The other images of the frame that held the same words when the file was read, which take the same edit.
    pub same: Vec<usize>,
    /// Which image of the frame `chosen` is, counted from 0, when there is more than one.
    pub nth: Option<usize>,
}

impl Editor<'_, '_> {
    /// The images of `shape` that take the words of its model: `None` for a shape that shows no picture, such as a text box beside one, and for an object frame. **The image is chosen as the reader
    /// chooses it** ([`words_image::holding`]): the one another program shows when it holds words, else the first that does. A shape that had no words in `edit` takes them in the one another program
    /// shows: the picture shown, unless that stands in for an SVG that is not drawn.
    pub(crate) fn picture_words_images(&self, shape: &ScanShape, model: Option<&Shape>, edit: &TextEdit) -> Option<WordsImages> {
        let model = model.filter(|model| shows_picture(model) && !is_object_frame(model))?;
        let had_words = edit.old.iter().any(|para| !para.chars.trim().is_empty());
        let kids = self.kids_of(shape);
        let places: Vec<usize> =
            kids.iter().enumerate().filter_map(|(at, kid)| matches!(kid, Kid::Child { what: ChildKind::Image, .. }).then_some(at)).collect();
        let shown = *places.get(kept_images(model).filter(|(after, _)| *after == 0).count())?;
        let has_words = |at| image_has_words(self.bytes, kids, at);
        let first = comes_first(model, &places, shown).unwrap_or(shown);
        let chosen = if had_words { words_image::holding(first, places.iter().copied(), has_words).unwrap_or(first) } else { first };
        // The other images that hold the words the shape had, as the file has them now: the session's own read of it may be of a file that a save has changed since.
        let holds_old = |&at: &usize| at != chosen && reads_as(self.bytes, image_paragraphs(kids, at), &edit.old);
        let same = if had_words { places.iter().copied().filter(holds_old).collect() } else { Vec::new() };
        let nth = places.iter().position(|&at| at == chosen).filter(|_| places.len() > 1);
        Some(WordsImages { chosen, same, nth })
    }

    /// The `draw:image` whose words the frame `shape` holds, when it holds no paragraph: where its start tag is, where its content ends and where it ends.
    pub(crate) fn image_without_words(&self, shape: &ScanShape, image: Option<usize>) -> Option<((usize, usize), usize, usize)> {
        if let Some(at) = image {
            let kids = self.kids_of(shape);
            if image_has_paragraph(kids, at) {
                return None;
            }
            return match kids.get(at) {
                Some(Kid::Child { what: ChildKind::Image, open, close_start, end, .. }) => Some((*open, *close_start, *end)),
                _ => None,
            };
        }
        let mut kids: Vec<Kid> = self.kids_of(shape).to_vec();
        keep_shown_image(&mut kids);
        if kids.iter().any(|kid| matches!(kid, Kid::Para { .. })) {
            return None;
        }
        let first = kids.iter().find_map(|kid| match *kid {
            Kid::Child { what: ChildKind::Image, open, close_start, end, .. } => Some(Some((open, close_start, end))),
            Kid::Child { what: ChildKind::TextBox | ChildKind::Object, .. } => Some(None),
            _ => None,
        });
        first.flatten()
    }

    /// The first words of a picture of the file: the paragraphs of the model in the `draw:image` that held none.
    pub(crate) fn first_words(
        &mut self,
        shape: &ScanShape,
        edit: &TextEdit,
        (open, close_start, end): ((usize, usize), usize, usize),
    ) -> Result<Retexted, WriteError> {
        let (paragraphs, done) = self.first_paragraphs(shape, edit)?;
        if close_start == end {
            let head = self.bytes.get(open.0.saturating_add(1)..open.1).unwrap_or_default();
            let length = head.iter().position(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>')).unwrap_or(head.len());
            let name = String::from_utf8_lossy(head.get(..length).unwrap_or_default()).into_owned();
            self.splicer.replace(open.1.saturating_sub(2), open.1, format!(">{paragraphs}</{name}>"));
        } else {
            self.splicer.insert(close_start, paragraphs);
        }
        Ok(done)
    }
}

/// The place of the image that comes first for the words though another picture is shown. The images that the shape keeps are those of the frame but the one shown, `shown`, in their order.
fn comes_first(shape: &Shape, places: &[usize], shown: usize) -> Option<usize> {
    if kept_images(shape).count().saturating_add(1) != places.len() {
        return None;
    }
    let mut others = places.iter().copied().filter(|&at| at != shown).zip(kept_images(shape));
    others.find_map(|(at, (_, image))| words_image::words_first(image).map(|_| at))
}

/// Whether `shape` shows an embedded object or a table, whose element it keeps, and is written as the frame of it.
pub(crate) fn is_object(shape: &Shape) -> bool {
    shape.kind == ShapeType::Foreign && shape.children.is_empty() && is_object_frame(shape)
}

/// Whether the shape holds a text: characters, a field or a marker.
pub(crate) fn holds_text(shape: &Shape) -> bool {
    shape.text.as_ref().is_some_and(|text| !text.parts.is_empty())
}

/// Whether the text of the shape has a character that is seen.
pub(crate) fn holds_words(shape: &Shape) -> bool {
    shape.text.iter().flat_map(|text| text.parts.iter()).any(|part| match part {
        TextPart::Chars(chars) | TextPart::Hidden(chars) => !chars.trim().is_empty(),
        TextPart::Fld { text, .. } => !text.trim().is_empty(),
        _ => false,
    })
}

/// Whether the shape is a picture whose `draw:image` holds its text.
pub(crate) fn in_image(shape: &Shape) -> bool {
    shows_picture(shape) && !is_object_frame(shape) && holds_text(shape)
}

/// Whether the image of the picture holds words of another program, which the shape keeps as markup. An element of another kind in the image takes no place from the shape's own.
pub(crate) fn holds_others_words(shape: &Shape) -> bool {
    shape
        .foreign
        .as_deref()
        .and_then(|foreign| foreign.ext.get())
        .is_some_and(|held| held.odf.kept.iter().any(|placed| matches!(&placed.node, RawNode::Element(el) if words_image::is_paragraph(&el.name))))
}

/// The other images that the frame of `shape` keeps, in order, each with where it stood: 0 before the picture shown.
fn kept_images(shape: &Shape) -> impl Iterator<Item = (u32, &RawElement)> {
    shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()).filter_map(|placed| match &placed.node {
        RawNode::Element(el) if el.name.rsplit_once(':').map_or(&*el.name, |(_, local)| local) == "image" => Some((placed.after, el)),
        _ => None,
    })
}

/// Whether a picture whose words are gone has another image in its frame that holds words. DiaCraft's data then says that the shape has none (`words="none"`), so that the reader takes none from them.
pub(crate) fn says_none(shape: &Shape) -> bool {
    let has_characters = shape.text.iter().flat_map(|text| text.parts.iter()).any(|part| match part {
        TextPart::Chars(chars) | TextPart::Hidden(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    });
    // (The words of a kept image that held the shape's leave with them. Those of the picture shown are not among the images kept, where another comes first for the words.)
    let others = || kept_images(shape).filter(|(_, image)| !words_image::held_same_words(image));
    shows_picture(shape)
        && !is_object_frame(shape)
        && !has_characters
        && (others().any(|(_, image)| words_image::kept_holds_words(image))
            || kept_images(shape).any(|(_, image)| words_image::words_first(image) == Some(ShownWords::Other)))
}

/// The paragraphs of `shape` that the check of the bytes made reads: those of the image that `expect` names, else all of them.
pub(crate) fn checked_paragraphs<'s>(scan: &'s Scan, shape: &ScanShape, expect: Option<&&Vec<Expect>>) -> Vec<&'s Kid> {
    let mut kids = scan.kids.get(shape.kids.0 as usize..shape.kids.1 as usize).unwrap_or_default();
    let nth = expect.into_iter().flat_map(|list| list.iter()).find_map(|one| if let Expect::Image { nth } = one { Some(*nth) } else { None });
    let images = || kids.iter().enumerate().filter(|(_, kid)| matches!(kid, Kid::Child { what: ChildKind::Image, .. }));
    if let Some((at, _)) = nth.and_then(|nth| images().nth(nth)) {
        kids = kids.get(at..image_end(kids, at)).unwrap_or_default();
    }
    kids.iter().filter(|kid| matches!(kid, Kid::Para { .. })).collect()
}

/// Why a change of the text of a foreign shape of the file has no place in it; `None` for a picture.
pub(crate) fn refused(old: &Shape, new: &Shape) -> Option<&'static str> {
    if [old, new].iter().any(|shape| !shows_picture(shape) || is_object_frame(shape)) {
        Some(WORDS_OBJECT_FRAME)
    } else {
        [old, new].iter().any(|shape| holds_others_words(shape)).then_some(WORDS_TAKEN)
    }
}

/// Leaves of the kids of a frame those of the `draw:image` at `at`, the picture whose words are the shape's: the paragraphs and breaks of the kids before it
/// become inert, and the kids after the image's are cut off.
pub(crate) fn keep_image(kids: &mut Vec<Kid>, at: usize) {
    let end = image_end(kids, at);
    kids.truncate(end);
    for kid in kids.get_mut(..at).into_iter().flatten() {
        if matches!(kid, Kid::Para { .. } | Kid::Break { .. }) {
            *kid = Kid::Alt { desc: false, plain: false, lead: 0, end: 0, content: (0, 0) };
        }
    }
}

/// Where the kids of the `draw:image` at `at` end: before the next frame child, title, description or glue point.
fn image_end(kids: &[Kid], at: usize) -> usize {
    let next = kids.iter().skip(at.saturating_add(1)).position(|kid| matches!(kid, Kid::Child { .. } | Kid::Alt { .. } | Kid::Glue { .. }));
    next.map_or(kids.len(), |after| at.saturating_add(1).saturating_add(after))
}

/// The kids of the `draw:image` at `at` that stand inside it: its paragraphs among them.
fn image_paragraphs(kids: &[Kid], at: usize) -> &[Kid] {
    kids.get(at.saturating_add(1)..image_end(kids, at)).unwrap_or_default()
}

/// Whether the `draw:image` at `at` holds any paragraph.
fn image_has_paragraph(kids: &[Kid], at: usize) -> bool {
    kids.iter().take(image_end(kids, at)).skip(at.saturating_add(1)).any(|kid| matches!(kid, Kid::Para { .. }))
}

/// Whether the `draw:image` at `at` holds words in its paragraphs.
fn image_has_words(bytes: &[u8], kids: &[Kid], at: usize) -> bool {
    kids.iter().take(image_end(kids, at)).skip(at.saturating_add(1)).any(|kid| match *kid {
        Kid::Para { open, empty: false, close_start, .. } => bytes.get(open.1..close_start).is_some_and(words_in_markup),
        _ => false,
    })
}

/// Whether the markup of a paragraph holds a character that is seen or a field.
fn words_in_markup(content: &[u8]) -> bool {
    let mut at = 0usize;
    while let Some(rest) = content.get(at..).filter(|rest| !rest.is_empty()) {
        if rest[0] == b'<' {
            if rest.starts_with(b"<!--") {
                at = at.saturating_add(rest.windows(3).position(|w| w == b"-->").map_or(rest.len(), |end| end + 3));
                continue;
            }
            if rest.starts_with(b"<![CDATA[") {
                let inner = &rest[9..];
                let end = inner.windows(3).position(|w| w == b"]]>");
                if text_has_words(&inner[..end.unwrap_or(inner.len())]) {
                    return true;
                }
                at = at.saturating_add(9).saturating_add(end.map_or(inner.len(), |end| end + 3));
                continue;
            }
            let end = tag_end(rest);
            let tag = &rest[1..end.min(rest.len())];
            if !tag.starts_with(b"/") {
                let name_end = tag.iter().position(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>')).unwrap_or(tag.len());
                let name = &tag[..name_end];
                let local = name.rsplit(|b| *b == b':').next().unwrap_or(name);
                if FIELDS.iter().any(|field| field.as_bytes() == local) {
                    return true;
                }
            }
            at = at.saturating_add(end).saturating_add(1);
        } else {
            let end = rest.iter().position(|b| *b == b'<').unwrap_or(rest.len());
            if text_has_words(&rest[..end]) {
                return true;
            }
            at = at.saturating_add(end);
        }
    }
    false
}

/// Whether a text slice holds a character that is not white space.
fn text_has_words(bytes: &[u8]) -> bool {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.chars().any(|c| !c.is_whitespace()),
        Err(_) => bytes.iter().any(|b| !b.is_ascii_whitespace()),
    }
}

/// The place of the `>` of the tag at the start of `rest`, past any quotes in its attributes.
fn tag_end(rest: &[u8]) -> usize {
    let mut quote = None;
    for (at, byte) in rest.iter().enumerate().skip(1) {
        match (*byte, quote) {
            (b'"' | b'\'', None) => quote = Some(*byte),
            (b, Some(open)) if b == open => quote = None,
            (b'>', None) => return at,
            _ => {}
        }
    }
    rest.len()
}

/// Leaves of the kids of a frame those of the first text box or image, which is what the frame shows: another program may write the words in each rendition of the picture, and the reader takes the first.
/// The image after a text box is a rendition of its words.
pub(crate) fn keep_shown_image(kids: &mut Vec<Kid>) {
    let is_image = |kid: &Kid| matches!(kid, Kid::Child { what: ChildKind::Image, .. });
    let shown = kids.iter().position(|kid| matches!(kid, Kid::Child { what: ChildKind::TextBox | ChildKind::Image, .. }));
    let Some(at) = shown else { return };
    let of_an_image = kids.get(at).is_some_and(is_image);
    let ends = |kid: &Kid| is_image(kid) || (of_an_image && matches!(kid, Kid::Child { .. } | Kid::Alt { .. } | Kid::Glue { .. }));
    let after = kids.iter().skip(at.saturating_add(1)).position(ends);
    if let Some(after) = after {
        kids.truncate(at.saturating_add(1).saturating_add(after));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/picture_words/tests.rs"]
mod tests;
