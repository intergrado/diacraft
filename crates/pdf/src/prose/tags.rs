//! The tag tree of a report's file: what a screen reader reads, in the order of the report.

use std::collections::HashMap;
use std::num::NonZeroU16;

use craft_pdf::write::backend as krilla;
use diacraft_report::{Block, Report};
use krilla::tagging::{Identifier, ListNumbering, Node, TableHeaderScope, Tag, TagGroup, TagTree};

use super::sheet::{Part, Tag as Said};
use crate::spoken::spoken;

/// The most characters of the title of a heading in the tree.
const MOST_IN_TITLE: usize = 1_000;

/// The tree being built. Its elements stand in one list and point at each other by index: content of one block comes on several sheets and goes into the element made for it first.
pub(super) struct Tags<'a> {
    report: &'a Report,
    /// Every element; the first is the document.
    elements: Vec<Element>,
    by_key: HashMap<Key, usize>,
    /// The lists that are open, the outermost first.
    lists: Vec<List>,
    /// The table of contents that is open.
    contents: Option<usize>,
}

/// One element of the tree.
struct Element {
    kind: Kind,
    children: Vec<Child>,
}

/// What an element holds.
enum Child {
    Element(usize),
    Leaf(Identifier),
}

/// What an element is.
#[derive(Clone)]
enum Kind {
    Document,
    Title,
    Paragraph,
    Heading(u8, String),
    Quote,
    Code,
    List(bool),
    Item,
    Label,
    Body,
    Table,
    Row,
    Head(bool),
    Cell,
    Caption,
    Figure(Option<String>),
    Contents,
    Entry,
    Link,
}

/// What an element is found again by.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Block(usize),
    Caption(usize),
    Item(usize),
    Label(usize),
    Body(usize),
    Table(usize),
    Row(usize, usize),
    Cell(usize, usize, usize),
}

/// A list that is open.
struct List {
    level: u8,
    element: usize,
    /// The last item of the list.
    item: usize,
    /// Whether it is numbered.
    numbered: bool,
}

impl<'a> Tags<'a> {
    /// The tree of `report`, with nothing in it yet.
    pub(super) fn new(report: &'a Report) -> Tags<'a> {
        let document = Element { kind: Kind::Document, children: Vec::new() };
        Tags { report, elements: vec![document], by_key: HashMap::new(), lists: Vec::new(), contents: None }
    }

    /// Puts the content `leaf`, the words of `source` for text, where `said` says it belongs. Gives the element it went into, for the links over it.
    pub(super) fn content(&mut self, said: Said, source: &str, leaf: Identifier) -> usize {
        let element = self.element_of(said, source);
        self.put(element, Child::Leaf(leaf));
        element
    }

    /// Makes the annotation `leaf` a link of `element`. An entry of the contents is a link with its words; any other link is the annotation in the element.
    pub(super) fn link(&mut self, element: usize, leaf: Identifier) {
        let words = match self.elements.get_mut(element) {
            Some(found) if matches!(found.kind, Kind::Entry) => std::mem::take(&mut found.children),
            _ => Vec::new(),
        };
        let link = self.add(element, Kind::Link);
        for child in words {
            self.put(link, child);
        }
        self.put(link, Child::Leaf(leaf));
    }

    /// The finished tree, in the language `lang`.
    pub(super) fn tree(mut self, lang: Option<String>) -> TagTree {
        let top = self.elements.first_mut().map(|document| std::mem::take(&mut document.children)).unwrap_or_default();
        let children = top.into_iter().map(|child| node(&mut self.elements, child)).collect::<Vec<_>>();
        TagTree::from(children).with_lang(lang)
    }

    /// The element that the content of `said` goes into, made when this is the first of it.
    fn element_of(&mut self, said: Said, source: &str) -> usize {
        match said.part {
            Part::ItemMark { level, number } => self.mark(said.block, level, number),
            Part::ItemBody { level } => self.body(said.block, level),
            Part::Head { row, column } => self.cell(said.block, row, column, true),
            Part::Cell { row, column } => self.cell(said.block, row, column, false),
            Part::ContentsEntry => self.entry(said.block),
            _ => self.block(said, source),
        }
    }

    /// The element of a block of its own, under the document. A new one ends the lists and the contents.
    fn block(&mut self, said: Said, source: &str) -> usize {
        // A caption has the number of its picture, and is an element of its own.
        let key = if said.part == Part::Caption { Key::Caption(said.block) } else { Key::Block(said.block) };
        if let Some(&element) = self.by_key.get(&key) {
            return element;
        }
        self.lists.clear();
        self.contents = None;
        let element = match said.part {
            Part::Title => self.add(0, Kind::Title),
            Part::Heading(level) => self.add(0, Kind::Heading(level, spoken(source, MOST_IN_TITLE))),
            Part::Quote => {
                let quote = self.add(0, Kind::Quote);
                self.add(quote, Kind::Paragraph)
            }
            Part::Code => {
                let paragraph = self.add(0, Kind::Paragraph);
                self.add(paragraph, Kind::Code)
            }
            Part::Caption => self.add(0, Kind::Caption),
            Part::Figure => self.add(0, Kind::Figure(self.alt_of(said.block))),
            _ => self.add(0, Kind::Paragraph),
        };
        self.by_key.insert(key, element);
        element
    }

    /// The label of a list item, in an item of the list that the level and the number say.
    fn mark(&mut self, block: usize, level: u8, number: Option<u32>) -> usize {
        if let Some(&label) = self.by_key.get(&Key::Label(block)) {
            return label;
        }
        self.contents = None;
        let numbered = number.is_some();
        self.lists.retain(|list| list.level <= level);
        // Another kind of list at this level, or numbers that begin again, is a list of its own.
        if self.lists.last().is_some_and(|list| list.level == level && (list.numbered != numbered || number == Some(1))) {
            self.lists.pop();
        }
        if self.lists.last().is_none_or(|list| list.level < level) {
            let parent = self.lists.last().map(|list| list.item);
            let parent = parent.map_or(0, |item| self.body_of(item));
            let element = self.add(parent, Kind::List(numbered));
            self.lists.push(List { level, element, item: element, numbered });
        }
        let list = self.lists.last().map_or(0, |list| list.element);
        let item = self.add(list, Kind::Item);
        if let Some(open) = self.lists.last_mut() {
            open.item = item;
        }
        let label = self.add(item, Kind::Label);
        self.by_key.insert(Key::Item(block), item);
        self.by_key.insert(Key::Label(block), label);
        label
    }

    /// The paragraph of the body of a list item. A block with no label is a further paragraph of the last item of its level.
    fn body(&mut self, block: usize, level: u8) -> usize {
        if let Some(&paragraph) = self.by_key.get(&Key::Body(block)) {
            return paragraph;
        }
        let item = match self.by_key.get(&Key::Item(block)).copied() {
            Some(item) => Some(item),
            None => {
                self.lists.retain(|list| list.level <= level);
                self.lists.iter().rev().find(|list| list.level <= level).map(|list| list.item)
            }
        };
        let body = item.map_or(0, |item| self.body_of(item));
        let paragraph = self.add(body, Kind::Paragraph);
        self.by_key.insert(Key::Body(block), paragraph);
        paragraph
    }

    /// The body of an item, made when the item has none.
    fn body_of(&mut self, item: usize) -> usize {
        let found = self.elements.get(item).and_then(|item| {
            item.children.iter().find_map(|child| match child {
                Child::Element(at) if matches!(self.elements.get(*at).map(|element| &element.kind), Some(Kind::Body)) => Some(*at),
                _ => None,
            })
        });
        match found {
            Some(body) => body,
            None => self.add(item, Kind::Body),
        }
    }

    /// The cell at `row` and `column` of the table of `block`, a head of its row or of its column when `head`.
    fn cell(&mut self, block: usize, row: usize, column: usize, head: bool) -> usize {
        if let Some(&cell) = self.by_key.get(&Key::Cell(block, row, column)) {
            return cell;
        }
        let table = self.table(block);
        let row_element = match self.by_key.get(&Key::Row(block, row)) {
            Some(&element) => element,
            None => {
                let element = self.add(table, Kind::Row);
                self.by_key.insert(Key::Row(block, row), element);
                element
            }
        };
        let of_column = head && row == 0 && self.has_header(block);
        let kind = if head { Kind::Head(of_column) } else { Kind::Cell };
        let cell = self.add(row_element, kind);
        self.by_key.insert(Key::Cell(block, row, column), cell);
        cell
    }

    /// The table of `block`, under the document.
    fn table(&mut self, block: usize) -> usize {
        if let Some(&table) = self.by_key.get(&Key::Table(block)) {
            return table;
        }
        self.lists.clear();
        self.contents = None;
        let table = self.add(0, Kind::Table);
        self.by_key.insert(Key::Table(block), table);
        table
    }

    /// The entry of the contents for `block`, in the table of contents that is open.
    fn entry(&mut self, block: usize) -> usize {
        if let Some(&entry) = self.by_key.get(&Key::Block(block)) {
            return entry;
        }
        self.lists.clear();
        let contents = match self.contents {
            Some(contents) => contents,
            None => self.add(0, Kind::Contents),
        };
        self.contents = Some(contents);
        let entry = self.add(contents, Kind::Entry);
        self.by_key.insert(Key::Block(block), entry);
        entry
    }

    /// Whether the table of `block` has a header row.
    fn has_header(&self, block: usize) -> bool {
        matches!(self.report.blocks().get(block), Some(Block::Table(table)) if !table.header.is_empty())
    }

    /// What the picture of `block` shows, when the report says it.
    fn alt_of(&self, block: usize) -> Option<String> {
        match self.report.blocks().get(block) {
            Some(Block::Picture(picture)) if !picture.alt.trim().is_empty() => Some(picture.alt.clone()),
            _ => None,
        }
    }

    /// Adds an element of `kind` to `parent`.
    fn add(&mut self, parent: usize, kind: Kind) -> usize {
        let at = self.elements.len();
        self.elements.push(Element { kind, children: Vec::new() });
        self.put(parent, Child::Element(at));
        at
    }

    fn put(&mut self, parent: usize, child: Child) {
        if let Some(parent) = self.elements.get_mut(parent) {
            parent.children.push(child);
        }
    }
}

/// `child` as the writer takes it, with all that it holds. The depth is that of the report's lists and tables, a few dozen at the most.
fn node(elements: &mut [Element], child: Child) -> Node {
    let at = match child {
        Child::Leaf(leaf) => return Node::Leaf(leaf),
        Child::Element(at) => at,
    };
    let Some(element) = elements.get_mut(at) else { return Node::Group(TagGroup::new(Tag::P)) };
    let kind = element.kind.clone();
    let children = std::mem::take(&mut element.children);
    let children: Vec<Node> = children.into_iter().map(|child| node(elements, child)).collect();
    Node::Group(group(kind, children))
}

/// The element of `kind` that holds `children`.
fn group(kind: Kind, children: Vec<Node>) -> TagGroup {
    match kind {
        Kind::Document | Kind::Paragraph => TagGroup::with_children(Tag::P, children),
        Kind::Title => TagGroup::with_children(Tag::Title, children),
        Kind::Heading(level, title) => {
            TagGroup::with_children(Tag::Hn(NonZeroU16::new(u16::from(level)).unwrap_or(NonZeroU16::MIN), Some(title)), children)
        }
        Kind::Quote => TagGroup::with_children(Tag::BlockQuote, children),
        Kind::Code => TagGroup::with_children(Tag::Code, children),
        Kind::List(numbered) => TagGroup::with_children(Tag::L(if numbered { ListNumbering::Decimal } else { ListNumbering::Disc }), children),
        Kind::Item => TagGroup::with_children(Tag::LI, children),
        Kind::Label => TagGroup::with_children(Tag::Lbl, children),
        Kind::Body => TagGroup::with_children(Tag::LBody, children),
        Kind::Table => TagGroup::with_children(Tag::Table, children),
        Kind::Row => TagGroup::with_children(Tag::TR, children),
        Kind::Head(column) => TagGroup::with_children(Tag::TH(if column { TableHeaderScope::Column } else { TableHeaderScope::Row }), children),
        Kind::Cell => TagGroup::with_children(Tag::TD, children),
        Kind::Caption => TagGroup::with_children(Tag::Caption, children),
        Kind::Figure(alt) => TagGroup::with_children(Tag::Figure(alt), children),
        Kind::Contents => TagGroup::with_children(Tag::TOC, children),
        Kind::Entry => TagGroup::with_children(Tag::TOCI, children),
        Kind::Link => TagGroup::with_children(Tag::Link, children),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/tags/tests.rs"]
mod tests;
