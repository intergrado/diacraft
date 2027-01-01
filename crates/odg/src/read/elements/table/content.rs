//! What a cell element holds that is read. It is found once for each element: a repeat can put one element under thousands of places, and
//! a file can fill that element with anything.

use std::collections::HashMap;

use diacraft_container::xml::{El, Node};

use super::grid::Element;
use crate::read::ITEM_BYTES;
use crate::read::elements::text;
use crate::read::values::names::Names;

/// The deepest element inside a paragraph or a list that is looked through for words.
pub(crate) const MOST_DEPTH: usize = 16;

/// The paragraphs and lists that one kind of place reads from an element.
#[derive(Default)]
pub(super) struct Paragraphs<'t> {
    pub list: Vec<&'t El>,
    /// What one reading of them looks through, in items: their elements, attributes and text, and the elements above them.
    pub items: usize,
}

/// The content of one cell element: what it gives where a cell begins with it, and what it adds where a span covers it.
pub(super) struct Content<'t> {
    pub own: Paragraphs<'t>,
    pub covered: Paragraphs<'t>,
}

/// The elements looked through so far, by address.
pub(super) type Looked<'t> = HashMap<usize, Content<'t>>;

/// The items of `el` without what is in it: itself, its attributes and their length.
fn own_items(el: &El) -> usize {
    let bytes = el.attrs.iter().fold(0usize, |sum, (_, value)| sum.saturating_add(value.len()));
    el.attrs.len().saturating_add(bytes / ITEM_BYTES).saturating_add(1)
}

/// The items of `el` and of everything in it.
fn items_of(el: &El) -> usize {
    let mut items = 0usize;
    let mut todo = vec![el];
    while let Some(el) = todo.pop() {
        items = items.saturating_add(own_items(el));
        for node in &el.children {
            match node {
                Node::El(child) => todo.push(child),
                Node::Text(t) | Node::CData(t) | Node::Comment(t) | Node::Pi { data: t, .. } => {
                    items = items.saturating_add(t.len() / ITEM_BYTES).saturating_add(1);
                }
            }
        }
    }
    items
}

/// Whether a paragraph or a list holds a character, or a mark that stands for one.
pub(crate) fn holds_words(el: &El, depth: usize) -> bool {
    el.children.iter().any(|node| match node {
        Node::Text(t) | Node::CData(t) => !t.trim().is_empty(),
        Node::El(child) => {
            matches!(child.name.rsplit(':').next(), Some("s" | "tab" | "line-break")) || (depth < MOST_DEPTH && holds_words(child, depth + 1))
        }
        Node::Comment(_) | Node::Pi { .. } => false,
    })
}

/// Looks through `element`: where it begins a cell, all its paragraphs and lists; where a span covers it, those that hold words.
pub(super) fn content<'t>(names: &mut Names<'t>, element: &Element<'t>) -> Content<'t> {
    let mut marks: Vec<usize> = element.within.iter().map(|&outer| names.enter(outer)).collect();
    marks.push(names.enter(element.el));
    let above = element.within.iter().copied().chain([element.el]).fold(0usize, |sum, el| sum.saturating_add(own_items(el)));
    let empty = || Paragraphs { list: Vec::new(), items: above };
    let mut found = Content { own: empty(), covered: empty() };
    for child in element.el.elements() {
        let mark = names.enter(child);
        if text::is_text(names, child) {
            let items = items_of(child);
            found.own.list.push(child);
            found.own.items = found.own.items.saturating_add(items);
            if holds_words(child, 0) {
                found.covered.list.push(child);
                found.covered.items = found.covered.items.saturating_add(items);
            }
        }
        names.leave(mark);
    }
    for mark in marks.into_iter().rev() {
        names.leave(mark);
    }
    found
}
