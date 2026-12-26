//! One outermost `text:list` of a shape's text, as its bytes hold it: the lists and the items round its paragraphs, and what stands between one paragraph and the next.
//!
//! The bytes between the paragraphs are read once, charged, and the paragraphs' own are stepped over. A list or an item that holds no paragraph is no level of the tree: it stands beside the
//! paragraphs, as a soft page break, a comment or an element of another program does ([`Beside`]).

mod walker;

use std::rc::Rc;

use diacraft_container::xml_scan::AttrSpan;

use super::super::{ParaAt, tag_end};
use crate::limits::Limits;
use crate::write::{WriteError, WriteWork};
use walker::Walker;

/// The words of a refusal of a list whose elements the writer cannot tell.
const WORDS_LIST_TAGS: &str = "a list whose elements are written under more than one prefix (the writer does not cut it)";

/// The words of a refusal of a list that takes more memory than a save may hold.
const WORDS_MEMORY: &str = "memory for the lists of a text";

/// What an element of a list is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write::paragraphs::text) enum Kind {
    List,
    Item,
    Header,
}

/// A tag of the file: where the white space before it starts, where it starts and where it ends.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::write::paragraphs::text) struct TagAt {
    pub(in crate::write::paragraphs::text) lead: usize,
    pub(in crate::write::paragraphs::text) start: usize,
    pub(in crate::write::paragraphs::text) end: usize,
}

/// A `text:list`, or an item or a header of one, that holds a paragraph.
#[derive(Debug)]
pub(in crate::write::paragraphs::text) struct Node {
    pub(in crate::write::paragraphs::text) kind: Kind,
    pub(in crate::write::paragraphs::text) open: TagAt,
    pub(in crate::write::paragraphs::text) close: TagAt,
    pub(in crate::write::paragraphs::text) parent: Option<usize>,
    /// How many elements of the lists are round it.
    pub(in crate::write::paragraphs::text) depth: usize,
    /// The list style in force in a list: the one it names, or that of the list round it.
    pub(in crate::write::paragraphs::text) style: Option<Rc<str>>,
    /// Its start tag declares a prefix.
    pub(in crate::write::paragraphs::text) declares: bool,
}

/// What stands in a list or an item beside its paragraphs, with the white space before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write::paragraphs::text) struct Beside {
    /// The element it is a child of.
    pub(in crate::write::paragraphs::text) holder: usize,
    pub(in crate::write::paragraphs::text) from: usize,
    pub(in crate::write::paragraphs::text) to: usize,
    /// It is an item with no paragraph.
    pub(in crate::write::paragraphs::text) item: bool,
    /// It holds something, or is something, besides lists and items.
    pub(in crate::write::paragraphs::text) holds: bool,
}

/// A piece of the bytes between two paragraphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write::paragraphs::text) enum Piece {
    Open(usize),
    Close(usize),
    Beside(Beside),
}

/// The lists of one outermost `text:list`.
#[derive(Debug, Default)]
pub(in crate::write::paragraphs::text) struct ListTree {
    pub(in crate::write::paragraphs::text) nodes: Vec<Node>,
    pieces: Vec<Piece>,
    /// For each paragraph, how many pieces stand before it, and the item it is a child of.
    lines: Vec<(usize, usize)>,
    /// The number of the first paragraph among those of the shape.
    first: usize,
    /// Where the element starts and ends.
    pub(in crate::write::paragraphs::text) span: (usize, usize),
    /// The bytes of memory it was counted for.
    pub(in crate::write::paragraphs::text) held: u64,
}

impl ListTree {
    /// Reads the list that the paragraph numbered `at` of `paras` is in. The paragraphs of one list follow one another.
    pub(in crate::write::paragraphs::text) fn read(
        bytes: &[u8],
        paras: &[ParaAt],
        at: usize,
        (limits, work): (&Limits, &mut WriteWork),
    ) -> Result<Option<ListTree>, WriteError> {
        let Some(span) = paras.get(at).and_then(|para| para.list) else { return Ok(None) };
        let inside = |para: &&ParaAt| para.list == Some(span);
        let before = paras.get(..at).unwrap_or_default().iter().rev().take_while(inside).count();
        let first = at.saturating_sub(before);
        let paras: Vec<(usize, usize)> = paras.get(first..).unwrap_or_default().iter().take_while(inside).map(|p| (p.open.0, p.end)).collect();
        let text: usize = paras.iter().map(|(from, to)| to.saturating_sub(*from)).fold(0, usize::saturating_add);
        work.charge_scan(span.1.saturating_sub(span.0).saturating_sub(text), limits)?;
        let start = span.0.saturating_add(white(bytes.get(span.0..span.1).unwrap_or_default()));
        let (name, _) = name_at(bytes, start).ok_or(WriteError::Unsupported(WORDS_LIST_TAGS))?;
        let tree = ListTree { first, span: (start, span.1), ..ListTree::default() };
        Walker::new(bytes, work, split(name).0, tree).run(&paras).map(Some)
    }

    /// The item (or header) that the paragraph numbered `para` of the shape is a child of.
    pub(in crate::write::paragraphs::text) fn item_of(&self, para: usize) -> Option<usize> {
        self.lines.get(para.checked_sub(self.first)?).map(|(_, item)| *item)
    }

    /// The element round the element `node`.
    pub(in crate::write::paragraphs::text) fn parent(&self, node: usize) -> Option<usize> {
        self.nodes.get(node)?.parent
    }

    /// How many elements of the lists are round `node`.
    pub(in crate::write::paragraphs::text) fn depth(&self, node: usize) -> usize {
        self.nodes.get(node).map_or(0, |node| node.depth)
    }

    /// The level of the list that `node` is, or is an item of: 1 for the outermost.
    pub(in crate::write::paragraphs::text) fn level(&self, node: usize) -> usize {
        (self.depth(node) / 2).saturating_add(1)
    }

    pub(in crate::write::paragraphs::text) fn kind(&self, node: usize) -> Option<Kind> {
        self.nodes.get(node).map(|node| node.kind)
    }

    /// Whether `node` is `inner` or one of the elements round it.
    pub(in crate::write::paragraphs::text) fn is_round(&self, node: usize, inner: Option<usize>) -> bool {
        let depth = self.depth(node);
        let mut at = inner;
        while let Some(here) = at {
            if self.depth(here) <= depth {
                return here == node;
            }
            at = self.parent(here);
        }
        false
    }

    /// The pieces before the paragraph numbered `para` of the shape, after the one before it; the last of the list for the number after its last paragraph.
    pub(in crate::write::paragraphs::text) fn gap(&self, para: usize) -> &[Piece] {
        let at = para.saturating_sub(self.first);
        let end_of = |at: usize| self.lines.get(at).map_or(self.pieces.len(), |(end, _)| *end);
        let from = at.checked_sub(1).map_or(0, end_of);
        self.pieces.get(from..end_of(at)).unwrap_or_default()
    }

    /// The numbers of the list's paragraphs among those of the shape: the first, and the one after the last.
    pub(in crate::write::paragraphs::text) fn paragraphs(&self) -> (usize, usize) {
        (self.first, self.first.saturating_add(self.lines.len()))
    }

    /// Whether a start tag of the lists declares a prefix.
    pub(in crate::write::paragraphs::text) fn declares(&self) -> bool {
        self.nodes.iter().any(|node| node.declares)
    }
}

/// The local name of an attribute of a start tag: `None` for a declaration.
pub(in crate::write::paragraphs::text) fn local_of<'a>(bytes: &'a [u8], attribute: &AttrSpan) -> Option<&'a str> {
    let name = std::str::from_utf8(bytes.get(attribute.name.0..attribute.name.1)?).ok()?;
    (!is_declaration(bytes, attribute)).then(|| split(name).1)
}

/// Whether an attribute of a start tag declares a prefix or the default namespace.
pub(in crate::write::paragraphs::text) fn is_declaration(bytes: &[u8], attribute: &AttrSpan) -> bool {
    bytes.get(attribute.name.0..attribute.name.1).is_some_and(|name| name == b"xmlns" || name.starts_with(b"xmlns:"))
}

/// The prefix and the local name of a qualified name.
pub(in crate::write::paragraphs::text) fn split(name: &str) -> (&str, &str) {
    name.split_once(':').unwrap_or(("", name))
}

/// The name of the start tag at `at`, and whether it is written empty.
pub(in crate::write::paragraphs::text) fn name_at(bytes: &[u8], at: usize) -> Option<(&str, bool)> {
    let end = tag_end(bytes, at)?;
    let tag = std::str::from_utf8(bytes.get(at.checked_add(1)?..end.checked_sub(1)?)?).ok()?;
    let name = tag.split(|c: char| c.is_ascii_whitespace() || c == '/').next().filter(|name| !name.is_empty())?;
    Some((name, tag.ends_with('/')))
}

/// How many bytes of white space `bytes` begins with.
fn white(bytes: &[u8]) -> usize {
    bytes.iter().take_while(|b| b.is_ascii_whitespace()).count()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/lists/tree/tests.rs"]
mod tests;
