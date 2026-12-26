//! A large page or master part, read from its bytes one shape at a time.
//!
//! What a tree of the part gives, the stream gives, in the same order and with the same charges, by the same code: `read_shapes` and `read_connects` take the children of the two lists from here
//! (`children.rs`), and everything else that stands in the root goes where the tree's goes (`content_part.rs`). What is held is the tree of one child, the start tags of the open elements, and
//! the copy that a part in UTF-16 is decoded into. A part is well-formed to its end or refuses the file, here after the shapes that stand before the fault.

use std::sync::Arc;

use diacraft_container::xml::{ParseOptions, PullLimits, Step, Walk, XmlText};
use diacraft_doc::Shape;
use diacraft_opc::XmlError;
use diacraft_opc::xml::{El, Node, parse_size};

use crate::error::VsdxError;
use crate::limits::STREAM_FROM_BYTES;
use crate::ns::{Scope, ScopeExt};
use crate::read::children::Children;
use crate::read::content_part::{Content, content_kind};
use crate::read::part_open::expected_root;
use crate::read::reader::{Parsed, Reader};
use crate::read::twin::PageTwin;
use crate::read::unheld::{TreeFigures, part_label};

/// A page or master part being read one child at a time.
pub(super) struct ContentStream<'t> {
    walk: Walk<'t>,
    name: &'t str,
    /// The bytes of the part's text, decoded.
    text_bytes: u64,
    /// The child that a list was given last, held until the next step.
    child: Option<Node>,
    /// What the pool was charged for the whole child given last.
    held: u64,
    /// What the pool was charged for the start tag of each open element, the root's first: held until the element ends.
    open: Vec<u64>,
    /// The items of the part read so far.
    items: usize,
    /// The most items of the whole part.
    most_items: usize,
    /// The drawing's own page, when the part is read back beside it.
    twin: Option<PageTwin<'t>>,
}

impl<'t> ContentStream<'t> {
    /// The part `name`, of the text `text`, of which nothing is read yet. Each child is held to `limits.xml` and to what the pool has left when it is read, and the part to
    /// `limits.max_document_nodes`.
    fn new(text: &'t XmlText<'_>, name: &'t str, limits: &PullLimits, twin: Option<PageTwin<'t>>) -> ContentStream<'t> {
        let text_bytes = text.as_str().len() as u64;
        let walk = text.walk(limits, ParseOptions::default());
        ContentStream { walk, name, text_bytes, child: None, held: 0, open: Vec::new(), items: 0, most_items: limits.max_document_nodes, twin }
    }

    /// The next step of the part, or `None` once its root has ended. `open` says which elements that stand in an open one are opened ([`Walk::next`]).
    ///
    /// **A child's tree is bounded before it is made**, by the items that the pool can hold beside what it holds now ([`Reader::xml_limits_of_child`]), charged at what it is, and given back at the
    /// next step: the caller has let go of it by then. The start tag of an element that is opened is held to the element's end.
    fn step(&mut self, reader: &mut Reader<'_>, open: impl FnMut(&El, usize) -> bool) -> Result<Option<Step>, VsdxError> {
        self.child = None;
        reader.give_bytes(std::mem::take(&mut self.held));
        let limits = reader.xml_limits_of_child(self.text_bytes.saturating_sub(self.walk.position() as u64))?;
        self.walk.set_child_items(limits.max_nodes);
        let read = self.walk.events();
        let step = self.walk.next(open);
        crate::work::xml_events(self.walk.events().saturating_sub(read));
        let step = step.map_err(|error| self.failure(reader, error))?;
        if let Some(step) = &step {
            self.hold(reader, step)?;
        }
        Ok(step)
    }

    /// Charges the pool for `step`, and notes its figures: the largest tree is the largest that was in hand, and the items, the depth and the attributes are those of the part.
    fn hold(&mut self, reader: &mut Reader<'_>, step: &Step) -> Result<(), VsdxError> {
        let (mut figures, opened) = match step {
            Step::Enter(head) => (TreeFigures::of(head), true),
            Step::Whole(node) => (TreeFigures::of_node(node), false),
            Step::Leave => {
                reader.give_bytes(self.open.pop().unwrap_or(0));
                return Ok(());
            }
        };
        self.items = self.items.saturating_add(self.walk.last_items());
        figures.items = self.items;
        figures.depth = figures.depth.saturating_add(self.open.len());
        let bytes = reader.xml.merge(&figures);
        reader.take_exact(bytes)?;
        if opened {
            self.open.push(bytes);
        } else {
            self.held = bytes;
        }
        Ok(())
    }

    /// The start tag of the root, which is opened whatever it is.
    fn root(&mut self, reader: &mut Reader<'_>) -> Result<El, VsdxError> {
        match self.step(reader, |_, _| true)? {
            Some(Step::Enter(root)) => Ok(root),
            // Never: the first step of a walk is its root, which is opened here.
            _ => Err(self.failure(reader, XmlError::Malformed { offset: 0, message: "no root element".to_owned() })),
        }
    }

    /// The next child of the list that was opened last, or `None` once the list has ended.
    pub(super) fn next_in_list(&mut self, reader: &mut Reader<'_>) -> Result<Option<&Node>, VsdxError> {
        if let Some(Step::Whole(child)) = self.step(reader, |_, _| false)? {
            self.child = Some(child);
        }
        Ok(self.child.as_ref())
    }

    /// Lets the drawing's own shapes take the place of the equal ones of `shapes`, the shapes of the page read so far.
    pub(super) fn share_run(&mut self, reader: &mut Reader<'_>, shapes: &mut [Arc<Shape>]) {
        if let Some(twin) = &mut self.twin {
            twin.hold_run(&mut reader.sheets, shapes);
        }
    }

    /// Reads what is left of the part and holds none of it, for a part whose root is not the one that is asked for: it is XML to its end, or it refuses the file as any part does.
    fn pass_over(&mut self, reader: &mut Reader<'_>) -> Result<(), VsdxError> {
        while self.step(reader, |_, _| true)?.is_some() {}
        self.finish(reader)
    }

    /// Reads what follows the root, and refuses what a tree would.
    fn finish(&mut self, reader: &mut Reader<'_>) -> Result<(), VsdxError> {
        let read = self.walk.events();
        let end = self.walk.finish();
        crate::work::xml_events(self.walk.events().saturating_sub(read));
        end.map_err(|error| self.failure(reader, error))
    }

    /// What the reader says of an error of the walk, at this part: the relationships of the part, or of a picture's, may have been read since it was begun. A part of more items than a part may
    /// have is too complex; a child of more than the pool can hold is a read past the pool ([`Reader::xml_failure`]).
    fn failure(&self, reader: &mut Reader<'_>, error: XmlError) -> VsdxError {
        reader.current_part = Some(part_label("an XML part", self.name));
        if matches!(error, XmlError::TooManyNodes { limit } if limit == self.most_items) {
            return VsdxError::Xml { part: self.name.to_owned(), error };
        }
        reader.xml_failure(self.name, error)
    }
}

impl Reader<'_> {
    /// The part `name` of the page or master `id`, whose bytes are `bytes`, one child at a time. `None`, and a warning, when its root is not that of its kind.
    pub(super) fn stream_content_part(&mut self, name: &str, bytes: &[u8], is_master: bool, id: u32) -> Result<Option<Parsed>, VsdxError> {
        crate::work::part_streamed();
        self.current_part = Some(part_label("an XML part", name));
        self.take_xml_bytes(bytes.len())?;
        // A part whose text the pool could not hold is refused here, before anything is made of it.
        self.xml_limits_settled(bytes)?;
        // The copy that a part in UTF-16 is decoded into is held for as long as the part is read.
        let copy = parse_size(bytes).copy_bytes;
        self.take_exact(copy)?;
        let text = XmlText::new(bytes).map_err(|error| self.xml_failure(name, error))?;
        let xml = &self.limits.opc.xml;
        // A save patches a part in UTF-16 as one tree, so it has no more items than a tree.
        let most_items = if copy == 0 { self.limits.max_part_items } else { self.limits.max_part_items.min(xml.max_nodes) };
        let limits = PullLimits { xml: xml.clone(), max_document_nodes: most_items };
        let twin = self.page_twin(is_master, id);
        let parsed = self.read_stream(ContentStream::new(&text, name, &limits, twin), is_master)?;
        drop(text);
        self.give_bytes(copy);
        Ok(parsed)
    }

    /// Reads all of `stream`: its root, its two lists one child at a time, and what stands beside them.
    fn read_stream(&mut self, mut stream: ContentStream<'_>, is_master: bool) -> Result<Option<Parsed>, VsdxError> {
        let (name, kind) = (stream.name, content_kind(is_master));
        let root = stream.root(self)?;
        let sc = Scope::empty().enter(&root);
        if !sc.is(&root, expected_root(kind)) {
            stream.pass_over(self)?;
            self.warn_of_root(name, kind);
            return Ok(None);
        }
        self.notes.report.namespaces.count(sc.ns_of(&root));
        let root_kept = self.note_root(name, &root, &sc)?;
        drop(root);
        self.top_up_ahead();
        let rels = self.content_rels(name)?;
        let mut content = Content::new(name, is_master, &rels, root_kept);
        while let Some(step) = stream.step(self, |child, _| content.list(child, &sc.enter(child)).is_some())? {
            match step {
                Step::Enter(head) => {
                    let csc = sc.enter(&head);
                    if let Some(list) = content.list(&head, &csc) {
                        self.read_list(&mut content, list, &head, &mut Children::Stream(&mut stream), &csc)?;
                    }
                }
                Step::Whole(node) => self.keep_in_root(&mut content, &node)?,
                Step::Leave => {}
            }
        }
        stream.finish(self)?;
        self.finish_content(content, expected_root(kind)).map(Some)
    }
}

/// Whether a page or master part of `bytes` bytes is read shape by shape, and not from a tree.
pub(crate) fn is_streamed(bytes: usize) -> bool {
    bytes >= crate::work::stream_from(STREAM_FROM_BYTES)
}
