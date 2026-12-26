//! The walk over the bytes of a list that makes its [`ListTree`].

use std::rc::Rc;

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use super::super::super::{element_end, tag_end};
use super::{Beside, Kind, ListTree, Node, Piece, TagAt, WORDS_LIST_TAGS, WORDS_MEMORY, is_declaration, local_of, name_at, split};
use crate::write::{WriteError, WriteWork};

/// The bytes of memory counted for each element of a list and for each piece between its paragraphs.
const ELEMENT_BYTES: u64 = 192;

/// The walk that reads a [`ListTree`].
pub(super) struct Walker<'a, 'w> {
    bytes: &'a [u8],
    work: &'w mut WriteWork,
    /// The prefix the outermost list is written under.
    prefix: &'a str,
    tree: ListTree,
    /// The elements open, each with how many pieces and how many paragraphs were read before it.
    open: Vec<(usize, usize, usize)>,
}

impl<'a, 'w> Walker<'a, 'w> {
    pub(super) fn new(bytes: &'a [u8], work: &'w mut WriteWork, prefix: &'a str, tree: ListTree) -> Walker<'a, 'w> {
        Walker { bytes, work, prefix, tree, open: Vec::new() }
    }

    /// Reads the list from its start tag to its end, stepping over the paragraphs at `paras`.
    pub(super) fn run(mut self, paras: &[(usize, usize)]) -> Result<ListTree, WriteError> {
        let refused = || WriteError::Unsupported(WORDS_LIST_TAGS);
        let mut at = self.tree.span.0;
        let mut next = 0usize;
        loop {
            self.work.order_steps = self.work.order_steps.saturating_add(1);
            let rest = self.bytes.get(at..self.tree.span.1).ok_or_else(refused)?;
            let Some(tag) = rest.iter().position(|b| *b == b'<') else { return Err(refused()) };
            let start = at.saturating_add(tag);
            // White space before a tag goes with it. Any other text in a list is no text of the shape's, and stays where it is.
            let blank = rest.get(..tag).unwrap_or_default().iter().rev().take_while(|b| b.is_ascii_whitespace()).count();
            let lead = start.saturating_sub(blank);
            if lead > at {
                self.beside((at, lead), false, true)?;
            }
            if let Some(&(from, to)) = paras.get(next)
                && start >= from
            {
                let item = self.open.last().map(|(node, ..)| *node).filter(|node| self.tree.kind(*node) != Some(Kind::List));
                let Some(item) = item.filter(|_| start == from) else { return Err(refused()) };
                self.tree.lines.try_reserve(1).map_err(|_| starved())?;
                self.tree.lines.push((self.tree.pieces.len(), item));
                next = next.saturating_add(1);
                at = to;
                continue;
            }
            let end = self.markup(TagAt { lead, start, end: start }, next)?;
            if self.open.is_empty() {
                let whole = next == paras.len() && end == self.tree.span.1;
                return if whole { Ok(self.tree) } else { Err(refused()) };
            }
            at = end;
        }
    }

    /// Reads the markup at `tag`, `lines` paragraphs having been read: a tag of a list, or anything else, which is stepped over whole. Gives where it ends.
    fn markup(&mut self, tag: TagAt, lines: usize) -> Result<usize, WriteError> {
        let refused = || WriteError::Unsupported(WORDS_LIST_TAGS);
        let tail = self.bytes.get(tag.start..self.tree.span.1).ok_or_else(refused)?;
        for (opens, closes) in [(&b"<!--"[..], &b"-->"[..]), (b"<![CDATA[", b"]]>"), (b"<?", b"?>")] {
            if tail.starts_with(opens) {
                let len = tail.windows(closes.len()).position(|w| w == closes).ok_or_else(refused)?.saturating_add(closes.len());
                let end = tag.start.saturating_add(len);
                self.beside((tag.lead, end), false, true)?;
                return Ok(end);
            }
        }
        let end = tag_end(self.bytes, tag.start).ok_or_else(refused)?;
        let tag = TagAt { end, ..tag };
        if tail.starts_with(b"</") {
            self.close(tag, lines)?;
            return Ok(end);
        }
        let (name, empty) = name_at(self.bytes, tag.start).ok_or_else(refused)?;
        let round = self.open.last().and_then(|(node, ..)| self.tree.kind(*node));
        let (prefix, local) = split(name);
        let kind = match (round, local) {
            _ if prefix != self.prefix => None,
            (Some(Kind::List), "list-item") => Some(Kind::Item),
            (Some(Kind::List), "list-header") => Some(Kind::Header),
            (None | Some(Kind::Item | Kind::Header), "list") => Some(Kind::List),
            _ => None,
        };
        match kind {
            Some(kind) if !empty => self.open(kind, tag, lines)?,
            _ => {
                let end = if empty { end } else { element_end(self.bytes, end, name).ok_or_else(refused)? };
                self.beside((tag.lead, end), kind == Some(Kind::Item), kind.is_none())?;
                return Ok(end);
            }
        }
        Ok(end)
    }

    fn open(&mut self, kind: Kind, tag: TagAt, lines: usize) -> Result<(), WriteError> {
        self.hold()?;
        self.work.charge_attribute_bytes(tag.end.saturating_sub(tag.start))?;
        let mut spans: Vec<AttrSpan> = Vec::new();
        tag_attributes(self.bytes, tag.start, tag.end, &mut spans).ok_or(WriteError::Unsupported(WORDS_LIST_TAGS))?;
        let parent = self.open.last().map(|(node, ..)| *node);
        let named = spans.iter().find(|a| local_of(self.bytes, a) == Some("style-name")).and_then(|a| self.bytes.get(a.value.0..a.value.1));
        // The style of a list that names none is that of the list round it, which is the parent of the item it stands in.
        let around = || parent.and_then(|item| self.tree.parent(item)).and_then(|list| self.tree.nodes.get(list)?.style.clone());
        let style = if kind == Kind::List { named.map(|name| Rc::from(crate::package::unescape(name))).or_else(around) } else { None };
        let declares = spans.iter().any(|a| is_declaration(self.bytes, a));
        let node = Node { kind, open: tag, close: TagAt::default(), parent, depth: self.open.len(), style, declares };
        self.tree.nodes.try_reserve(1).map_err(|_| starved())?;
        self.open.try_reserve(1).map_err(|_| starved())?;
        self.open.push((self.tree.nodes.len(), self.tree.pieces.len(), lines));
        self.tree.nodes.push(node);
        self.piece(Piece::Open(self.tree.nodes.len().saturating_sub(1)))
    }

    /// The end tag of the innermost element open. One that held no paragraph is no element of the lists: it stands beside the paragraphs, whole.
    fn close(&mut self, tag: TagAt, lines: usize) -> Result<(), WriteError> {
        let Some((node, pieces, before)) = self.open.pop() else { return Err(WriteError::Unsupported(WORDS_LIST_TAGS)) };
        if before == lines {
            let Some(empty) = self.tree.nodes.get(node) else { return Err(WriteError::Unsupported(WORDS_LIST_TAGS)) };
            let (lead, item) = (empty.open.lead, empty.kind == Kind::Item);
            let inside = self.tree.pieces.get(pieces..).unwrap_or_default();
            let holds = inside.iter().any(|piece| matches!(piece, Piece::Beside(beside) if beside.holds));
            self.tree.nodes.truncate(node);
            self.tree.pieces.truncate(pieces);
            return self.beside((lead, tag.end), item, holds);
        }
        if let Some(held) = self.tree.nodes.get_mut(node) {
            held.close = tag;
        }
        self.piece(Piece::Close(node))
    }

    /// Notes what stands beside the paragraphs from `from` to `to`: an item with no paragraph (`item`), or something that `holds` more than lists and items.
    fn beside(&mut self, (from, to): (usize, usize), item: bool, holds: bool) -> Result<(), WriteError> {
        let holder = self.open.last().map(|(node, ..)| *node).ok_or(WriteError::Unsupported(WORDS_LIST_TAGS))?;
        self.piece(Piece::Beside(Beside { holder, from, to, item, holds }))
    }

    fn piece(&mut self, piece: Piece) -> Result<(), WriteError> {
        self.hold()?;
        self.tree.pieces.try_reserve(1).map_err(|_| starved())?;
        self.tree.pieces.push(piece);
        Ok(())
    }

    /// Counts one element or piece against the memory a save may hold.
    fn hold(&mut self) -> Result<(), WriteError> {
        self.work.hold(ELEMENT_BYTES, WORDS_MEMORY)?;
        self.tree.held = self.tree.held.saturating_add(ELEMENT_BYTES);
        Ok(())
    }
}

fn starved() -> WriteError {
    WriteError::Limit { what: WORDS_MEMORY, max: 0 }
}
