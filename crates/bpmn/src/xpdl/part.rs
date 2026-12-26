//! An element of XPDL with the elements of XPDL in it: what another namespace has is not there.

use diacraft_container::xml::El;

use crate::names::Names;
use crate::text::Gathered;

/// An element of XPDL with the elements of XPDL in it.
#[derive(Debug)]
pub(super) struct Part<'a> {
    pub(super) el: &'a El,
    pub(super) parts: Vec<Part<'a>>,
}

impl<'a> Part<'a> {
    /// The parts of `el`, an element of one of the namespaces `own`. The tree is no deeper than the XML reader's limit.
    pub(super) fn new(el: &'a El, own: [&str; 2], names: &mut Names<'a>) -> Part<'a> {
        names.enter(el);
        let mut parts = Vec::new();
        for child in el.elements() {
            names.enter(child);
            let is_own = own.contains(&names.binding(child.prefix()).unwrap_or_default());
            names.leave(child);
            if is_own {
                parts.push(Part::new(child, own, names));
            }
        }
        names.leave(el);
        Part { el, parts }
    }

    /// Whether the element holds text that is more than white space. XPDL has no extension element of BPMN, so the text is read with no namespace of the elements round it.
    pub(super) fn says_something(&self) -> bool {
        crate::text::says_something(self.el, &mut Names::default())
    }

    /// Adds the text of the element to `gathered`.
    pub(super) fn gather(&self, gathered: &mut Gathered) {
        gathered.push_text_of(self.el, &mut Names::default());
    }

    /// The name of the element, less its prefix.
    pub(super) fn name(&self) -> &'a str {
        self.el.local()
    }

    /// The first element `name` in this one.
    pub(super) fn part(&self, name: &str) -> Option<&Part<'a>> {
        self.parts.iter().find(|part| part.name() == name)
    }

    /// Every element `name` in this one.
    pub(super) fn all<'p>(&'p self, name: &'p str) -> impl Iterator<Item = &'p Part<'a>> {
        self.parts.iter().filter(move |part| part.name() == name)
    }

    /// Every element `item` in the lists `list` of this one.
    pub(super) fn listed<'p>(&'p self, list: &'p str, item: &'p str) -> impl Iterator<Item = &'p Part<'a>> {
        self.all(list).flat_map(move |list| list.all(item))
    }

    /// What the attribute `name` says, less the blanks round it. `None` when it says nothing.
    pub(super) fn word(&self, name: &str) -> Option<&'a str> {
        let el: &'a El = self.el;
        el.attr(name).map(str::trim).filter(|word| !word.is_empty())
    }

    /// Whether the attribute `name` says yes, or `usual` when it says nothing that is one or the other.
    pub(super) fn flag(&self, name: &str, usual: bool) -> bool {
        match self.word(name) {
            Some(word) if word == "1" || word.eq_ignore_ascii_case("true") => true,
            Some(word) if word == "0" || word.eq_ignore_ascii_case("false") => false,
            _ => usual,
        }
    }

    /// Whether the element is there with nothing in it: no attribute, no element and no text.
    pub(super) fn is_empty(&self) -> bool {
        self.el.attrs.is_empty() && self.parts.is_empty() && !self.says_something()
    }
}
