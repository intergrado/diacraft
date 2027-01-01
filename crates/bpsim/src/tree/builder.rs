//! One pass over a `BPSimData` that makes the tree, counts it against the limits and looks up every prefix.

use diacraft_doc::{RawElement, RawNode};

use super::{Element, Node};
use crate::error::Unreadable;
use crate::limits::{MAX_CALENDAR_BYTES, MAX_DEPTH, MAX_ELEMENTS, MAX_ENTRIES, MAX_SCENARIOS};
use crate::names::{Names, Space, prefix};
use crate::schema::{CALENDAR, ENTRY, EXPRESSION};
use crate::selection::Selection;

/// What a pass gives.
pub(crate) struct Built {
    /// The `BPSimData`.
    pub(crate) data: Element,
    /// How many elements are under it.
    pub(crate) elements: usize,
    /// How many of them are entries of a scenario.
    pub(crate) entries: usize,
    /// For each scenario in turn, whether DiaCraft's prefix stands for DiaCraft's namespace in it, and at last the same for `BPSimData` itself.
    pub(crate) own_bound: Vec<bool>,
}

/// The pass: what it has counted, and the names in scope where it stands.
pub(crate) struct Builder<'n, 'a> {
    names: &'n mut Names<'a>,
    own: &'n str,
    elements: usize,
    entries: usize,
    calendars: usize,
    own_bound: Vec<bool>,
}

/// An element whose children are being read: the next of them, and what is made of it so far.
struct Open<'a> {
    source: &'a RawElement,
    next: usize,
    made: Element,
}

impl<'n, 'a> Builder<'n, 'a> {
    /// A pass inside `names`, the scope `BPSimData` stands in. `own` is DiaCraft's prefix there.
    pub(crate) fn new(names: &'n mut Names<'a>, own: &'n str) -> Builder<'n, 'a> {
        Builder { names, own, elements: 0, entries: 0, calendars: 0, own_bound: Vec::new() }
    }

    /// The tree of `data`. The elements that are open stand in a list, so the depth of the data is no depth of calls.
    ///
    /// # Errors
    /// The limit the data passes. The pass ends there.
    pub(crate) fn build(mut self, data: &'a RawElement) -> Result<Built, Unreadable> {
        let mut last = self.open(data);
        let own_in_data = self.names.space(self.own) == Space::Own;
        let mut open: Vec<Open<'a>> = Vec::new();
        loop {
            match last.source.children.get(last.next) {
                Some(RawNode::Element(child)) => {
                    last.next = last.next.saturating_add(1);
                    let next = self.open(child);
                    self.count(&next.made, &last.made, open.len())?;
                    open.push(std::mem::replace(&mut last, next));
                }
                Some(other) => {
                    last.next = last.next.saturating_add(1);
                    if let (RawNode::Text(text), true) = (other, last.made.is(CALENDAR)) {
                        self.calendars = self.calendars.saturating_add(text.len());
                        if self.calendars > MAX_CALENDAR_BYTES {
                            return Err(Unreadable::Calendars);
                        }
                    }
                    last.made.children.push(Node::Other(other.clone()));
                }
                None => {
                    self.names.leave(last.source);
                    let Some(outer) = open.pop() else {
                        self.own_bound.push(own_in_data);
                        return Ok(Built { data: last.made, elements: self.elements, entries: self.entries, own_bound: self.own_bound });
                    };
                    let done = std::mem::replace(&mut last, outer);
                    last.made.children.push(Node::Element(done.made));
                }
            }
        }
    }

    /// `source` with its declarations in scope and nothing in it yet.
    fn open(&mut self, source: &'a RawElement) -> Open<'a> {
        self.names.enter(source);
        let made = Element {
            name: source.name.clone(),
            space: self.names.space(prefix(&source.name)),
            unread: false,
            attrs: source.attrs.clone(),
            children: Vec::with_capacity(source.children.len()),
        };
        Open { source, next: 0, made: Element { unread: self.is_unread(&made), ..made } }
    }

    /// Whether `el` is an expression that is no selection DiaCraft reads. The prefixes in it are looked up here, where they are in scope.
    fn is_unread(&self, el: &Element) -> bool {
        el.is(EXPRESSION)
            && el.attr("value").is_some_and(|text| Selection::read_where(text, |prefix| self.names.space(prefix) == Space::Bpsim).is_none())
    }

    /// Counts `el`, a child of `outer` with `above` elements between `outer` and `BPSimData`, itself among them.
    fn count(&mut self, el: &Element, outer: &Element, above: usize) -> Result<(), Unreadable> {
        self.elements = self.elements.saturating_add(1);
        if above >= MAX_DEPTH {
            return Err(Unreadable::Depth);
        }
        if above == 0 && el.is("Scenario") {
            self.own_bound.push(self.names.space(self.own) == Space::Own);
            if self.own_bound.len() > MAX_SCENARIOS {
                return Err(Unreadable::Scenarios);
            }
        }
        if above == 1 && el.is(ENTRY) && outer.is("Scenario") {
            self.entries = self.entries.saturating_add(1);
            if self.entries > MAX_ENTRIES {
                return Err(Unreadable::Entries);
            }
        }
        if self.elements > MAX_ELEMENTS { Err(Unreadable::Elements) } else { Ok(()) }
    }
}
