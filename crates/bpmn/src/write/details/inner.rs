//! The elements of the model in one detail, and the words in them that name other elements.

use std::borrow::Cow;

use diacraft_container::xml::{El, Node};

use crate::names::{INSTANCE, MODEL, Names, declared};
use crate::schema::{Child, Content, Form, Holds, Is, Kind, own_type};

/// The prefix that every element of the model has in an entry and in the file.
const PREFIX: &str = "bpmn";

/// An element of the model in a detail: the detail itself, when it is one, or one in it. The settings of other programs in a detail are none.
pub(super) struct Inner<'a> {
    pub(super) el: &'a El,
    /// The place it has among the children of the element round it, by its number, and what the schema says of that.
    pub(super) at: usize,
    pub(super) place: &'static Child,
    /// The element round it. `None` for the detail itself.
    pub(super) within: Option<usize>,
    /// Where the elements in it end, which stand right behind it.
    pub(super) end: usize,
}

/// A value or a text in a detail that is written otherwise than it stands there.
pub(super) struct Word<'a> {
    /// The element that has it. `None` for a detail that is an attribute.
    pub(super) inner: Option<usize>,
    /// The attribute that it is the value of, with its prefix. `None` for the text of the element.
    pub(super) attribute: Option<&'a str>,
    pub(super) says: Cow<'a, str>,
    pub(super) leads: Leads<'a>,
}

/// Where a word leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Leads<'a> {
    /// To an element of the file. The attribute may be one that its element has to have.
    Closed { kind: Kind, is_required: bool },
    /// Outside, or nowhere, or to a root element of this kind. A word without a prefix may be one of a namespace that the file does not take it for.
    Open { kind: Option<Kind>, space: Option<&'a str> },
    /// To a type of the schema, by its name without a prefix.
    Type,
}

/// What a detail holds: its elements of the model, each before those in it, and the words in them, in the same order.
#[derive(Default)]
pub(super) struct Walk<'a> {
    pub(super) inner: Vec<Inner<'a>>,
    pub(super) words: Vec<Word<'a>>,
}

/// The declarations that a detail stands in, and the namespace of the file's own elements.
pub(super) struct Around<'a, 'n> {
    pub(super) names: &'n mut Names<'a>,
    pub(super) target: &'a str,
}

impl<'a> Walk<'a> {
    /// What `el` holds, which stands at `place`, the one with the number `at`. `None` when it is no element that the schema knows there, or when a word in it has a prefix that stands for
    /// nothing. It is no deeper than a detail may be, which bounds the calls.
    pub(super) fn of(el: &'a El, (at, place): (usize, &'static Child), around: &mut Around<'a, '_>) -> Option<Walk<'a>> {
        if !is_of_model(el) {
            return None;
        }
        let mut walk = Walk::default();
        walk.element(el, (at, place), None, around)?;
        Some(walk)
    }

    fn element(&mut self, el: &'a El, (at, place): (usize, &'static Child), within: Option<usize>, around: &mut Around<'a, '_>) -> Option<()> {
        around.names.enter(el);
        let me = self.inner.len();
        self.inner.push(Inner { el, at, place, within, end: 0 });
        match place.element(el.local()) {
            Some(element) => {
                let own = own_type(el, element, around.names).ok()?;
                for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
                    if name.contains(':') {
                        self.type_of(me, name, value, around);
                    } else {
                        let attribute = own.attribute(name)?;
                        self.words.extend(word(attribute.form, attribute.is_required, Cow::Borrowed(value), around, (Some(me), Some(name)))?);
                    }
                }
                for child in el.elements() {
                    around.names.enter(child);
                    let uri = around.names.expand(&child.name, false).map(|(uri, _)| uri);
                    around.names.leave(child);
                    if uri != Some(MODEL) {
                        continue;
                    }
                    // A person's words hold no element of the model, and one with another prefix is none that a drawing has.
                    if !is_of_model(child) || own.content == Content::Words {
                        return None;
                    }
                    let (at, place) = own.child(child.local())?;
                    if place.is != Is::Settings {
                        self.element(child, (at, place), Some(me), around)?;
                    }
                }
            }
            None => {
                let Holds::Value(form) = place.holds else { return None };
                self.words.extend(word(form, false, text(el), around, (Some(me), None))?);
            }
        }
        let end = self.inner.len();
        if let Some(inner) = self.inner.get_mut(me) {
            // Set now, for only now are all in it met.
            inner.end = end;
        }
        around.names.leave(el);
        Some(())
    }

    /// Adds the attribute `name` when it says of which type its element is, in another way than the file says it.
    fn type_of(&mut self, inner: usize, name: &'a str, value: &'a str, around: &mut Around<'a, '_>) {
        if around.names.expand(name, true) != Some((INSTANCE, "type")) {
            return;
        }
        let local = value.trim().rsplit(':').next().unwrap_or_default();
        if value.strip_prefix(PREFIX).and_then(|rest| rest.strip_prefix(':')) != Some(local) {
            self.words.push(Word { inner: Some(inner), attribute: Some(name), says: Cow::Borrowed(local), leads: Leads::Type });
        }
    }
}

/// The names in scope round every detail: those that the file always declares and a detail counts on.
pub(super) fn names<'a>() -> Names<'a> {
    let mut names = Names::default();
    names.bind(PREFIX, MODEL);
    names.bind("xsi", INSTANCE);
    names
}

/// Whether `el`, a child of an element of the model, is one too, and one of those that a detail is made of.
pub(in crate::write) fn is_of_model(el: &El) -> bool {
    el.prefix() == PREFIX && el.attr("xmlns:bpmn").is_none_or(|uri| uri == MODEL)
}

/// The elements of the model in `el` that have an id, itself counted, each before those in it. The element is no deeper than a detail may be.
pub(super) fn with_ids(el: &El) -> Vec<&str> {
    let mut found = Vec::new();
    add_ids(el, &mut found);
    found
}

fn add_ids<'a>(el: &'a El, found: &mut Vec<&'a str>) {
    if !is_of_model(el) || el.is("extensionElements") {
        return;
    }
    found.extend(el.attr("id"));
    el.elements().for_each(|child| add_ids(child, found));
}

/// The word that `value` is, when `form` makes it one, as the attribute `attribute` or else the text of the element `inner`. `None` when it has a prefix that stands for nothing, and `Some(None)`
/// for a value that is no word.
pub(super) fn word<'a>(
    form: Form,
    is_required: bool,
    value: Cow<'a, str>,
    around: &mut Around<'a, '_>,
    (inner, attribute): (Option<usize>, Option<&'a str>),
) -> Option<Option<Word<'a>>> {
    let (kind, is_open) = match form {
        Form::Closed(kind) | Form::Bare(kind) => (Some(kind), false),
        Form::Open(kind) => (kind, true),
        _ => return Some(None),
    };
    let says = trimmed(value);
    let Some((prefix, _)) = says.split_once(':') else {
        let leads = match kind {
            Some(kind) if !is_open => Leads::Closed { kind, is_required },
            _ => Leads::Open { kind, space: other_space(around) },
        };
        return Some(Some(Word { inner, attribute, says, leads }));
    };
    let uri = around.names.binding(prefix)?;
    let (Some(kind), false, true) = (kind, is_open, uri == around.target) else {
        // It names something outside, and is kept as it stands with its prefix.
        return Some(None);
    };
    let says = match says {
        Cow::Borrowed(says) => Cow::Borrowed(says.split_once(':').map_or(says, |(_, local)| local)),
        Cow::Owned(says) => Cow::Owned(says.split_once(':').map_or_else(String::new, |(_, local)| local.to_owned())),
    };
    Some(Some(Word { inner, attribute, says, leads: Leads::Closed { kind, is_required } }))
}

/// The namespace of a word without a prefix, when the file would take it for one of another: its own.
fn other_space<'a>(around: &mut Around<'a, '_>) -> Option<&'a str> {
    around.names.binding("").filter(|uri| !uri.is_empty() && *uri != MODEL && *uri != crate::names::OWN && *uri != around.target)
}

fn trimmed(value: Cow<'_, str>) -> Cow<'_, str> {
    match value {
        Cow::Borrowed(value) => Cow::Borrowed(value.trim()),
        Cow::Owned(value) => Cow::Owned(value.trim().to_owned()),
    }
}

/// The text of `el`, which holds nothing else.
fn text(el: &El) -> Cow<'_, str> {
    if let [Node::Text(text) | Node::CData(text)] = el.children.as_slice() { Cow::Borrowed(text) } else { Cow::Owned(el.text()) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/details/inner/tests.rs"]
mod tests;
