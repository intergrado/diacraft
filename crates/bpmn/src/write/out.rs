//! The text of a file while it is written.

mod keeps;

use std::borrow::Cow;

use diacraft_container::xml::{El, Node, escape, first_bad_char, write_element, xml_char};

use super::limits::{ATTRIBUTE, FILE};
use super::number::number;
use super::part::Place;
use super::room::Further;
use super::settings::{Kept, Visit};
use super::{Details, Refusal, Written};
use crate::limits::{MAX_ATTRIBUTE_BYTES, MAX_FILE_BYTES};

use keeps::Keeps;

/// The text of a file while it is written: an element on each line, two blanks of indent to a level, and no blank in an element that holds text.
///
/// Room is asked for before the text grows. Once something cannot be written nothing more is, and [`Out::finish`] says why.
///
/// What is kept for an element stands among what the writer makes for it ([`Out::keep`]): whoever writes an element writes its own children in the order of the schema, and each kept one comes
/// before the first of them that it has to stand before.
pub(super) struct Out<'a> {
    bytes: Vec<u8>,
    /// The elements that are not closed yet, the innermost last.
    open: Vec<Open<'a>>,
    inside: Inside,
    dropped: u64,
    refusal: Option<Refusal>,
    /// The elements in the order they are written, when whoever writes asks for them.
    pub(super) visits: Option<Vec<Visit>>,
}

/// An element that is not closed yet.
struct Open<'a> {
    name: &'static str,
    keeps: Option<Keeps<'a>>,
    /// Its place among the visits, when it is one.
    visit: Option<usize>,
}

/// What the innermost open element holds so far.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Inside {
    /// Nothing: its start tag still takes attributes.
    Tag,
    Text,
    Elements,
}

impl<'a> Out<'a> {
    /// A text that holds the XML declaration.
    pub(super) fn new() -> Out<'a> {
        let bytes = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".to_vec();
        Out { bytes, open: Vec::new(), inside: Inside::Elements, dropped: 0, refusal: None, visits: None }
    }

    /// The whole text, or the first reason why there is none.
    pub(super) fn finish(self) -> Result<Written, Refusal> {
        match self.refusal {
            Some(refusal) => Err(refusal),
            None => Ok(Written { bytes: self.bytes, dropped: self.dropped, settings: Kept::default(), details: Details::default() }),
        }
    }

    /// Ends the writing with `refusal`, when nothing ended it before.
    pub(super) fn refuse(&mut self, refusal: Refusal) {
        self.refusal.get_or_insert(refusal);
    }

    /// Counts characters that were left out before the text came here.
    pub(super) fn drop_more(&mut self, more: u64) {
        self.dropped = self.dropped.saturating_add(more);
    }

    /// Opens an element, which takes attributes until something else is written.
    pub(super) fn begin(&mut self, name: &'static str) {
        self.kept_children(Some(name));
        if let Some(visit) = self.visit_of_open() {
            visit.children.push(name);
        }
        self.line();
        self.push("<");
        self.push(name);
        self.open.push(Open { name, keeps: None, visit: None });
        self.inside = Inside::Tag;
    }

    /// Notes the element that was just opened as `at`, when the elements are asked for.
    pub(super) fn visit(&mut self, at: Place) {
        let depth = self.open.len();
        if let (Some(visits), Some(open)) = (&mut self.visits, self.open.last_mut()) {
            open.visit = Some(visits.len());
            visits.push(Visit { at, name: open.name, depth, takes_content: false, attributes: Vec::new(), children: Vec::new() });
        }
    }

    /// Keeps `further` for the element that was just opened. An attribute of it takes the place of the writer's own of that name, and its children are written each in its place.
    pub(super) fn keep(&mut self, further: &'a Further) {
        if let Some(open) = self.open.last_mut() {
            open.keeps = Keeps::of(open.name, further);
        }
    }

    /// Closes the innermost open element.
    pub(super) fn end(&mut self) {
        self.kept_children(None);
        let Some(Open { name, .. }) = self.open.pop() else { return };
        if self.inside == Inside::Tag {
            self.push("/>\n");
        } else {
            if self.inside == Inside::Elements {
                self.indent();
            }
            self.push("</");
            self.push(name);
            self.push(">\n");
        }
        self.inside = Inside::Elements;
    }

    /// Adds an attribute of the writer's own to the element that was just opened, or the one that is kept in its place. So an attribute stands where it stood, whether the drawing says it or a
    /// detail does.
    pub(super) fn attribute(&mut self, name: &'static str, value: &str) {
        if let Some(kept) = self.open.last_mut().and_then(|open| open.keeps.as_mut()).and_then(|keeps| keeps.place_attribute(name)) {
            return self.further_attribute(name, kept);
        }
        if let Some(visit) = self.visit_of_open() {
            visit.attributes.push((name, value.to_owned()));
        }
        self.further_attribute(name, value);
    }

    /// Whether the kept attribute `name` of the element that was just opened stands there already.
    pub(super) fn is_placed(&self, name: &str) -> bool {
        self.open.last().and_then(|open| open.keeps.as_ref()).is_some_and(|keeps| keeps.is_placed(name))
    }

    /// Adds an attribute that is not the writer's own to the element that was just opened.
    pub(super) fn further_attribute(&mut self, name: &str, value: &str) {
        let value = self.take(value);
        let length = value.chars().map(escape::attribute_char_len).fold(0_usize, usize::saturating_add);
        if length > MAX_ATTRIBUTE_BYTES {
            return self.refuse(ATTRIBUTE.refusal());
        }
        self.push(" ");
        self.push(name);
        self.push("=\"");
        if self.has_room(length) {
            escape::attribute(&mut self.bytes, &value);
        }
        self.push("\"");
    }

    /// Adds an attribute, when `value` holds a character that XML allows.
    pub(super) fn said(&mut self, name: &'static str, value: &str) {
        if value.chars().any(xml_char) {
            self.attribute(name, value);
        } else {
            self.drop_more(dropped(value));
        }
    }

    /// Adds an attribute that is a number.
    pub(super) fn number(&mut self, name: &'static str, value: f64) {
        match number(value) {
            Some(text) => self.attribute(name, &text),
            None => self.refuse(Refusal::Fault(format!("{name} is no number"))),
        }
    }

    /// Writes with `write` what the file says in another place too, so that no character is counted twice.
    pub(super) fn again(&mut self, write: impl FnOnce(&mut Self)) {
        let dropped = self.dropped;
        write(self);
        self.dropped = dropped;
    }

    /// Writes the text of the element that was just opened. It holds nothing else.
    pub(super) fn text(&mut self, value: &str) {
        self.kept_children(None);
        let value = self.take(value);
        if value.is_empty() {
            return;
        }
        if self.inside == Inside::Tag {
            self.push(">");
        }
        self.inside = Inside::Text;
        if self.has_room(text_length(&value)) {
            escape::text(&mut self.bytes, &value);
        }
    }

    /// Writes an element that holds `text` alone, when it holds a character that XML allows.
    pub(super) fn leaf(&mut self, name: &'static str, text: &str) {
        if text.chars().any(xml_char) {
            self.begin(name);
            self.text(text);
            self.end();
        } else {
            self.drop_more(dropped(text));
        }
    }

    /// Writes `el` and all it holds as it is, on a line of its own.
    pub(super) fn element(&mut self, el: &El) {
        self.line();
        self.as_it_is(el);
        self.push("\n");
        self.inside = Inside::Elements;
    }

    /// Writes a comment on a line of its own. The caller has seen that it may stand in a file.
    pub(super) fn comment(&mut self, text: &str) {
        self.line();
        self.comment_as_it_is(text);
        self.push("\n");
        self.inside = Inside::Elements;
    }

    /// Writes the element `name` with `nodes` in it, and no blank anywhere: the text of the element round it follows at once.
    pub(super) fn inline(&mut self, name: &'static str, nodes: &[Node]) {
        self.kept_children(Some(name));
        self.push(if self.inside == Inside::Tag { "><" } else { "<" });
        self.push(name);
        self.push(">");
        for node in nodes {
            match node {
                Node::El(el) => self.as_it_is(el),
                Node::Comment(text) => self.comment_as_it_is(text),
                Node::Text(_) | Node::CData(_) | Node::Pi { .. } => {}
            }
        }
        self.push("</");
        self.push(name);
        self.push(">");
        self.inside = Inside::Text;
    }

    /// Writes the kept children of the innermost open element that stand before its child `name`, or with none all that are left.
    pub(super) fn kept_children(&mut self, name: Option<&str>) {
        while let Some(keeps) = self.open.last_mut().and_then(|open| open.keeps.as_mut()) {
            let is_beside_text = keeps.is_beside_text();
            let Some(el) = keeps.next(name) else { return };
            if is_beside_text {
                // A blank round it would be one of the text.
                if self.inside == Inside::Tag {
                    self.push(">");
                }
                self.as_it_is(el);
                self.inside = Inside::Text;
            } else {
                self.element(el);
            }
        }
    }

    /// The innermost open element among the visits, when it is one.
    fn visit_of_open(&mut self) -> Option<&mut Visit> {
        let at = self.open.last()?.visit?;
        self.visits.as_mut()?.get_mut(at)
    }

    fn as_it_is(&mut self, el: &El) {
        if self.refusal.is_none()
            && let Err(error) = write_element(&mut self.bytes, el)
        {
            self.refuse(Refusal::Fault(format!("an element that was added to it cannot be written: {error}")));
        }
    }

    fn comment_as_it_is(&mut self, text: &str) {
        self.push("<!--");
        self.push(text);
        self.push("-->");
    }

    /// Begins a line in the innermost open element.
    fn line(&mut self) {
        if self.inside == Inside::Tag {
            self.push(">\n");
        }
        self.indent();
    }

    fn indent(&mut self) {
        for _ in 0..self.open.len() {
            self.push("  ");
        }
    }

    /// `value` without the characters that XML does not allow, which are counted.
    fn take<'v>(&mut self, value: &'v str) -> Cow<'v, str> {
        self.drop_more(dropped(value));
        clean(value)
    }

    fn push(&mut self, more: &str) {
        if self.has_room(more.len()) {
            self.bytes.extend_from_slice(more.as_bytes());
        }
    }

    /// Whether `more` bytes may still be written. The first that may not end the writing.
    fn has_room(&mut self, more: usize) -> bool {
        if self.refusal.is_none() && self.bytes.len().saturating_add(more) > MAX_FILE_BYTES {
            self.refuse(FILE.refusal());
        }
        self.refusal.is_none()
    }
}

/// `text` without the characters that XML 1.0 does not allow.
pub(super) fn clean(text: &str) -> Cow<'_, str> {
    if first_bad_char(text).is_none() { Cow::Borrowed(text) } else { Cow::Owned(text.chars().filter(|c| xml_char(*c)).collect()) }
}

/// How many characters of `text` XML 1.0 does not allow.
pub(super) fn dropped(text: &str) -> u64 {
    let count = text.chars().filter(|c| !xml_char(*c)).count();
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// How many bytes `text` takes as the text of an element.
fn text_length(text: &str) -> usize {
    let length = |byte: u8| match byte {
        b'&' | b'\r' => 5,
        b'<' | b'>' => 4,
        _ => 1,
    };
    text.bytes().map(length).fold(0_usize, usize::saturating_add)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/out/tests.rs"]
mod tests;
