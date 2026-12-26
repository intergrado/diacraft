//! A walk over a document that gives one element at a time, with its place in the bytes of the part ([`XmlText::walk`](crate::xml::XmlText::walk)).
//!
//! It is made for a page of any number of shapes: for reading one at a time, and for a save that copies the bytes of those that did not change.

use std::ops::Range;

use super::{El, Encoding, Node, Parser, XmlError};

/// A walk over a document ([`XmlText::walk`](crate::xml::XmlText::walk)): the caller says which elements are **opened**, and is given what stands in them one [`Step`] at
/// a time, each with its place in the bytes of the part. What is held is the step being read and the names of the open elements.
///
/// **The steps are the document**: the tree put together from them is the one [`parse_with`](crate::xml::parse_with) makes of the same bytes, whatever is opened. What a
/// tree refuses a walk refuses, in the same words and at the same place, after the steps that stand before the fault.
pub struct Walk<'t> {
    parser: Parser<'t>,
    /// How many elements are open. They are the first ones of the parser's stack, which holds their names and nothing else of them; what stands above them there is the
    /// child being read.
    open: usize,
    /// The element entered last was written empty (`<a/>`): its end is the next step, and nothing is read for it.
    ends: bool,
    /// Where the step given last stands in the decoded text; before the first one, the empty range where the text begins.
    last: Range<usize>,
    /// The items of the step given last.
    last_items: usize,
}

/// What [`Walk::next`] gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// An element that the caller opened begins: its name and attributes, and no children. What stands in it follows, up to its [`Step::Leave`].
    Enter(El),
    /// Any other child of an open element, with everything in it: an element that is not opened, a run of text and references, a CDATA section, a comment or an
    /// instruction. A root that is not opened is the one step of its document.
    Whole(Node),
    /// The innermost open element ends.
    Leave,
}

impl<'t> Walk<'t> {
    /// The walk of what `parser` reads, from the start of its text.
    pub(super) fn new(parser: Parser<'t>) -> Walk<'t> {
        // The parser's reader drops a byte order mark that the text itself begins with (one that follows the part's own), and the root stands after it.
        let mark = '\u{FEFF}';
        let begins = if parser.text.starts_with(mark) { mark.len_utf8() } else { 0 };
        Walk { parser, open: 0, ends: false, last: begins..begins, last_items: 0 }
    }

    /// The next step, or `None` once the root has ended. What follows the root is not read here: [`Walk::finish`] reads it.
    ///
    /// `open` is asked at each start tag that stands directly in an open element, with the element's name and attributes and its depth (1 for the root), whether that
    /// element is opened. The root is always asked. An element inside one that is not opened is not asked: it is part of a [`Step::Whole`].
    ///
    /// The limit of one tree ([`PullLimits::xml`](crate::xml::PullLimits::xml)) is that of one step: a child past it is refused at the item that passes it, before the
    /// rest of its tree is made. An error ends the walk, and what a call after it gives means nothing.
    pub fn next(&mut self, mut open: impl FnMut(&El, usize) -> bool) -> Result<Option<Step>, XmlError> {
        let mut start = self.last.end;
        if std::mem::take(&mut self.ends) {
            return Ok(Some(self.give(Step::Leave, start)));
        }
        while self.parser.root.is_none() {
            let above = self.parser.stack.len();
            if self.parser.step()? {
                // The document ends before its root does: `close` says which of the two faults that is.
                return self.parser.close().map(|_| None);
            }
            let depth = self.parser.stack.len();
            let direct = above == self.open;
            if depth > above {
                if direct && let Some(head) = self.enter(&mut open) {
                    return Ok(Some(self.give(Step::Enter(head), start)));
                }
                continue;
            }
            if depth < self.open {
                self.leave();
                return Ok(Some(self.give(Step::Leave, start)));
            }
            if depth > self.open || self.text_goes_on() {
                continue;
            }
            match self.take() {
                Some(Node::El(el)) if direct && open(&el, depth.saturating_add(1)) => {
                    self.ends = true;
                    return Ok(Some(self.give(Step::Enter(el), start)));
                }
                Some(node) => return Ok(Some(self.give(Step::Whole(node), start))),
                // What stands before the root is no step.
                None => start = self.position(),
            }
        }
        Ok(None)
    }

    /// Reads what is left of the document, the steps not yet given included, and refuses what a tree would: an element that is never closed, a second root, text after
    /// the root. Every element left is opened, so nothing is held and a child is no longer held to the limit of one step; the document's limit counts on.
    pub fn finish(&mut self) -> Result<(), XmlError> {
        while self.next(|_, _| true)?.is_some() {}
        while !self.parser.step()? {}
        Ok(())
    }

    /// Where the step given last stands in the bytes of the part, a byte order mark counted: the start tag of a [`Step::Enter`], everything of a [`Step::Whole`], the end
    /// tag of a [`Step::Leave`]. An element written empty has its tag in `Enter`, and in `Leave` the empty range after it. **Each step begins where the one before it
    /// ends**, so the places of all steps, one after another, are the part from the root's start to its end.
    ///
    /// Before the first step it is an empty range. `None` for a part in UTF-16, at any time: a walk reads its decoded text, which has no places in the bytes.
    pub fn span(&self) -> Option<Range<usize>> {
        let mark = self.parser.mark;
        (self.parser.encoding == Encoding::Utf8).then(|| self.last.start.saturating_add(mark)..self.last.end.saturating_add(mark))
    }

    /// Sets the most items **the next step** may have, in place of the limit the walk was begun with, as [`Pull::set_child_items`](crate::xml::Pull::set_child_items) does
    /// for a child of the root.
    pub fn set_child_items(&mut self, max_nodes: usize) {
        self.parser.limits.max_nodes = max_nodes;
    }

    /// The items of the step given last, as the limits count them: all of a [`Step::Whole`], the tag and the attributes of a [`Step::Enter`], none of a [`Step::Leave`].
    /// Those of all steps together are the items of the document. Zero before the first step.
    pub fn last_items(&self) -> usize {
        self.last_items
    }

    /// The events read so far, in the units of [`Work::xml_events`](crate::work::Work::xml_events).
    pub fn events(&self) -> u64 {
        self.parser.events
    }

    /// How far into the decoded text the walk has read, in bytes of it (UTF-8, whatever the part was written in): the end of the step given last, and the end of the text
    /// once [`Walk::finish`] has read it.
    pub fn position(&self) -> usize {
        // What the reader has left, and not its own count, which leaves out a mark that it dropped.
        self.parser.text.len().saturating_sub(self.parser.reader.get_ref().len())
    }

    /// Opens the element whose start tag was just read, if the caller says so: the head is the caller's, and the parser keeps the name, which it says when the element is
    /// never closed.
    fn enter(&mut self, open: &mut impl FnMut(&El, usize) -> bool) -> Option<El> {
        let depth = self.parser.stack.len();
        let el = self.parser.stack.last_mut().filter(|el| open(el, depth))?;
        self.open = depth;
        Some(El { name: el.name.clone(), attrs: std::mem::take(&mut el.attrs), children: Vec::new() })
    }

    /// The innermost open element has ended. The parser has put what it held of it, the name, in its parent as it does with every element, and it is taken out again.
    fn leave(&mut self) {
        self.open = self.parser.stack.len();
        if let Some(parent) = self.parser.stack.last_mut() {
            parent.children.pop();
        }
    }

    /// Whether the last thing read is a run of text of the innermost open element that has not ended: what follows is no markup, but a reference or the text after one.
    fn text_goes_on(&self) -> bool {
        let text = matches!(self.parser.stack.last().and_then(|el| el.children.last()), Some(Node::Text(_)));
        text && self.parser.text.as_bytes().get(self.position()).is_some_and(|next| *next != b'<')
    }

    /// The child of the innermost open element that was just read, out of the parser's hands, or the root when none is open. Nothing before the root.
    fn take(&mut self) -> Option<Node> {
        match self.parser.stack.last_mut() {
            Some(parent) => parent.children.pop(),
            // An empty element stays as the root, by which the parser knows a second one.
            None => self.parser.root.as_mut().map(|root| Node::El(std::mem::take(root))),
        }
    }

    /// `step`, which stands from `start` to where the walk has read, as the one given last. The step after it has the limit of one tree to itself.
    fn give(&mut self, step: Step, start: usize) -> Step {
        self.last = start..self.position();
        self.last_items = std::mem::take(&mut self.parser.nodes);
        step
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/xml/walk/tests.rs"]
mod tests;
