//! A technical detail of the standard, as the reader finds it on an element of the file.

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};

use super::{Missed, Once, Within, attribute_bytes, attributes_bytes, element_bytes};
use crate::names::declared;
use crate::write::model::Text;

/// A technical detail of the standard on an element of the file: an attribute, or a child whole.
#[derive(Debug, Default)]
pub(crate) struct Detail<'a> {
    /// The name of the attribute or the local name of the child.
    pub(crate) name: &'a str,
    /// What it says. `None` for one that is left out, which `missed` tells of.
    pub(crate) says: Option<Says>,
    pub(crate) unless: Unless<'a>,
    /// The ids by which it names root elements that are kept.
    pub(crate) names: Once<'a>,
    pub(crate) missed: Missed,
    pub(crate) within: Within<'a>,
    /// The child that it is a copy of.
    pub(crate) source: Option<&'a El>,
    /// Whether something drawn holds it, or would hold it had it not been left out.
    pub(super) is_given: bool,
}

/// What a detail says, as a drawing keeps it.
#[derive(Debug)]
pub(crate) enum Says {
    /// The value of the attribute, and the declarations that it needs from further out.
    Attribute { value: String, declarations: Vec<(String, String)> },
    /// The child, which stands alone.
    Child(El),
}

/// What makes a detail none after all, which is known only when the pages are made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Unless<'a> {
    #[default]
    Nothing,
    /// The notes of the element, plain ones, when a shape or a page holds them.
    Noted,
    /// This data association, when a line shows it.
    Line(*const El),
    /// What the writer makes for the data associations of an activity or an event, when a line shows each of them.
    Made,
    /// This id, or what has it and says no more, when nothing that is kept names it.
    Unnamed(&'a str),
}

/// What a holder does with a detail.
pub(crate) enum Answer {
    /// The drawing says it.
    Drops,
    Takes,
    /// It takes it, and this is what the drawing gave for the name.
    TakesBeside(Text),
}

impl<'a> Detail<'a> {
    pub(crate) fn new(name: &'a str, unless: Unless<'a>) -> Detail<'a> {
        Detail { name, unless, ..Detail::default() }
    }

    /// The value of an attribute that is kept.
    pub(crate) fn value(&self) -> Option<&str> {
        if let Some(Says::Attribute { value, .. }) = &self.says { Some(value) } else { None }
    }

    /// Takes the detail beside `given`, what the drawing gives for this name, when that is something else.
    pub(crate) fn beside(&self, given: &Text) -> Answer {
        match self.value() {
            Some(value) if value.trim() == given.trim() => Answer::Drops,
            Some(_) => Answer::TakesBeside(Text::clone(given)),
            None => Answer::Takes,
        }
    }

    /// How many bytes of memory a copy of it takes.
    pub(super) fn bytes(&self) -> usize {
        match &self.says {
            None => 0,
            Some(Says::Attribute { value, declarations }) => attribute_bytes(self.name, value).saturating_add(attributes_bytes(declarations)),
            Some(Says::Child(el)) => element_bytes(el),
        }
    }

    /// Adds a copy of what it says to `details`.
    pub(super) fn put_into(&self, details: &mut El) {
        match &self.says {
            None => {}
            Some(Says::Attribute { value, declarations }) => {
                // The declarations stand before every other attribute, each once: all of them are of one element. One element may need hundreds, so those there are looked up
                // and the new ones go in together.
                let behind = details.attrs.iter().take_while(|(name, _)| declared(name).is_some()).count();
                let new: Vec<(String, String)> = {
                    let there: HashSet<&str> = details.attrs.iter().map(|(name, _)| name.as_str()).collect();
                    declarations.iter().filter(|(name, _)| !there.contains(name.as_str())).cloned().collect()
                };
                details.attrs.splice(behind..behind, new);
                details.attrs.push((self.name.to_owned(), value.clone()));
            }
            Some(Says::Child(el)) => details.children.push(Node::El(el.clone())),
        }
    }
}
