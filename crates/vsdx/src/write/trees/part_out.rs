//! A part of the file as text, written one node after the other.

use diacraft_opc::xml::{self, El, Node, XmlWriteError};

use crate::write::{R, WriteError};

/// A part of the file as text, written one node after the other, for a part whose tree is never held whole.
///
/// It holds the text and the names of the open elements. For the same nodes the text is, byte for byte, what [`xml::to_bytes`] makes of their tree: the start tag of an element that is opened stays
/// open until the first node in it, or its end, says whether the element is empty (`<a/>` and not `<a></a>`).
pub(in crate::write) struct PartOut {
    /// The name of the part, for the words of a refusal. `None` for a part that is only measured: its text is let go of as it is written, and a node that cannot be written counts nothing.
    part: Option<String>,
    out: Vec<u8>,
    /// The bytes that were let go of.
    gone: u64,
    /// The open elements, the root's first.
    open: Vec<Open>,
}

/// An element that is open: its name, and whether its start tag has ended.
struct Open {
    name: String,
    filled: bool,
}

impl PartOut {
    /// Starts the part `part`: `prolog` (the bytes before the root), or the XML declaration when there is none, and the start tag of `root`, whose children are not written.
    pub(in crate::write) fn begin(part: &str, root: &El, prolog: &[u8]) -> R<PartOut> {
        PartOut::start(Some(part.to_owned()), root, prolog)
    }

    /// Starts a part that is only measured ([`PartOut::written`]), with the XML declaration.
    pub(in crate::write) fn measure(root: &El) -> R<PartOut> {
        PartOut::start(None, root, &[])
    }

    fn start(part: Option<String>, root: &El, prolog: &[u8]) -> R<PartOut> {
        let mut made = PartOut { part, out: Vec::new(), gone: 0, open: Vec::new() };
        let head = xml::to_bytes(&head_of(root), prolog, &[], true).map(|text| made.out = text);
        made.opened(root, 0, head)?;
        Ok(made)
    }

    /// Opens `el` in the element that is open: its start tag is written, and none of its children.
    pub(in crate::write) fn open(&mut self, el: &El) -> R<()> {
        let start = self.fill();
        let head = xml::write_element(&mut self.out, &head_of(el));
        self.opened(el, start, head)
    }

    /// Writes `node`, with everything in it, in the element that is open.
    pub(in crate::write) fn put(&mut self, node: &Node) -> R<()> {
        crate::work::part_text(self.out.capacity());
        let start = self.fill();
        let made = match node {
            Node::El(el) => xml::write_element(&mut self.out, el),
            other => write_beside_elements(&mut self.out, other),
        };
        self.settle(start, made)
    }

    /// Ends the element that was opened last. The root stays open until the part ends ([`PartOut::finish`]).
    pub(in crate::write) fn close(&mut self) {
        if self.open.len() > 1 {
            self.end_element();
        }
    }

    /// The bytes written so far.
    pub(in crate::write) fn written(&self) -> u64 {
        self.gone.saturating_add(self.out.len() as u64)
    }

    /// Ends every element that is open.
    pub(in crate::write) fn end(&mut self) {
        while !self.open.is_empty() {
            self.end_element();
        }
    }

    /// Ends the part: → its text.
    pub(in crate::write) fn finish(mut self) -> Vec<u8> {
        self.end();
        self.out
    }

    /// Ends the start tag of the element that is open, when nothing stands in it yet. → where the text ends now.
    fn fill(&mut self) -> usize {
        if let Some(open) = self.open.last_mut()
            && !open.filled
        {
            open.filled = true;
            self.out.push(b'>');
        }
        self.out.len()
    }

    /// Notes that `el` is open once its start tag is written from `start` on: the writer of a tree has ended the tag as that of an empty element, and the end is taken off again.
    fn opened(&mut self, el: &El, start: usize, written: Result<(), XmlWriteError>) -> R<()> {
        if written.is_ok() {
            self.out.truncate(self.out.len().saturating_sub("/>".len()));
        }
        self.open.push(Open { name: el.name.clone(), filled: false });
        self.settle(start, written)
    }

    /// Ends the element that was opened last.
    fn end_element(&mut self) {
        let Some(open) = self.open.pop() else { return };
        if open.filled {
            self.out.extend_from_slice(b"</");
            self.out.extend_from_slice(open.name.as_bytes());
            self.out.push(b'>');
        } else {
            self.out.extend_from_slice(b"/>");
        }
        self.let_go();
    }

    /// What was written from `start` on is kept when it was `made`, and else taken back: a refusal, but for a part that is only measured.
    fn settle(&mut self, start: usize, made: Result<(), XmlWriteError>) -> R<()> {
        if made.is_err() {
            self.out.truncate(start);
        }
        self.let_go();
        match (made, &self.part) {
            (Err(error), Some(part)) => Err(WriteError::Xml { part: part.clone(), error }),
            _ => Ok(()),
        }
    }

    /// Lets go of the text of a part that is only measured, and counts it.
    fn let_go(&mut self) {
        if self.part.is_none() {
            self.gone = self.written();
            self.out.clear();
        }
    }
}

/// `el` with none of its children.
fn head_of(el: &El) -> El {
    El { name: el.name.clone(), attrs: el.attrs.clone(), children: Vec::new() }
}

/// Writes a node that is no element (a text, a comment, an instruction): the writer of a tree writes it in an element of its own, whose tags are left out here.
fn write_beside_elements(out: &mut Vec<u8>, node: &Node) -> Result<(), XmlWriteError> {
    let mut alone = Vec::new();
    xml::write_element(&mut alone, &El { name: "a".to_owned(), attrs: Vec::new(), children: vec![node.clone()] })?;
    let inside = "<a>".len()..alone.len().saturating_sub("</a>".len());
    out.extend_from_slice(alone.get(inside).unwrap_or_default());
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/part_out/tests.rs"]
mod tests;
