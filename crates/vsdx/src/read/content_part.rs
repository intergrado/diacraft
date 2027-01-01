//! A page or master content part: its shapes, its connects and what its root keeps, from its tree or shape by shape (`content_stream.rs`).

use std::collections::HashSet;

use diacraft_doc::{Connects, Kept, SharedVec};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::price::heap;

use crate::error::{LimitKind, VsdxError};
use crate::ns::{Scope, ScopeExt};
use crate::read::children::Children;
use crate::read::content_stream::is_streamed;
use crate::read::cost::PARSED_BYTES;
use crate::read::held::Derived;
use crate::read::part_open::{OpenedPart, PartKind, expected_root};
use crate::read::reader::{Parsed, Reader, RelMap};
use crate::read::shape::PartState;

/// What has been read of a page or master part, and where a node that is kept goes.
pub(super) struct Content<'a> {
    ps: PartState<'a>,
    parsed: Parsed,
    root_kept: Kept,
    /// What the part's `Shapes` holds besides its shapes, once it is read.
    shapes_kept: Option<Kept>,
    /// What the part's `Connects` holds besides its connects, once it is read.
    connects_kept: Option<Kept>,
    /// The lists of the root that are read so far.
    typed: usize,
}

/// A list that stands in the root of a page or master part.
#[derive(Clone, Copy)]
pub(super) enum List {
    Shapes,
    Connects,
}

impl<'a> Content<'a> {
    /// Nothing read yet of the part `name`, whose relationships are `rels` and whose root keeps `root_kept`.
    pub(super) fn new(name: &'a str, is_master: bool, rels: &'a RelMap, root_kept: Kept) -> Content<'a> {
        Content {
            ps: PartState { name, is_master, rels, shapes: 0, markers: 0, ids: HashSet::new(), derived: Derived::default() },
            parsed: Parsed { shapes: SharedVec::new(), connects: Connects::new(), ext: Vec::new(), shape_count: 0, markers: 0, items: 0, cells: 0 },
            root_kept,
            shapes_kept: None,
            connects_kept: None,
            typed: 0,
        }
    }

    /// The list that `child`, a child of the root whose scope is `csc`, is read as: the first `Shapes` and the first `Connects` of ours. Any other child, a second list among them, is kept whole.
    pub(super) fn list(&self, child: &El, csc: &Scope) -> Option<List> {
        if !csc.ns_of(child).is_ours() {
            return None;
        }
        match child.local() {
            "Shapes" if self.shapes_kept.is_none() => Some(List::Shapes),
            "Connects" if self.connects_kept.is_none() => Some(List::Connects),
            _ => None,
        }
    }
}

impl Reader<'_> {
    /// The shapes and connects of a page or master part, parsed once however many rows name it. `None` (and a note) when it cannot be read:
    /// not in the package, XML that is not accepted, or a root that is not `PageContents` (or `MasterContents`).
    ///
    /// The part is read as that of the page or master `id`: its shapes are the drawing's own where it is read back beside the drawing it was written from (`twin.rs`).
    ///
    /// **A part named again is shared and charged again.** The second row gets the first's shapes (one copy, `SharedVec`), but every per-document
    /// budget is charged for the part as many times as it is used: the shapes, the cells and the items. What the budgets bound is what a walker of
    /// the document meets, and a walker (`Document::check_limits`, the oracle, a renderer) visits a shared list once for each page that holds it: a
    /// thousand pages that name one part of a million shapes would otherwise be a document of a billion shapes at the price of one.
    pub(super) fn parse_content_part(&mut self, name: &str, is_master: bool, id: u32) -> Result<Option<Parsed>, VsdxError> {
        let key = content_key(name, is_master);
        if let Some(found) = self.parsed.get(&key).cloned() {
            if let Some(again) = &found {
                self.charge_again(again)?;
            }
            return Ok(found);
        }
        self.staying(|reader| reader.take_bytes(PARSED_BYTES.saturating_add(heap(key.len()))))?;
        let (items_before, cells_before) = (self.sheets.items_left(), self.sheets.cells_left());
        let units = self.sheets.units_met();
        // A part that is not XML this reader accepts refuses the file, whatever the reason: not well-formed, a DTD or an entity, or past an
        // XML limit. A page that opened empty with a warning no one reads would look like a drawing with nothing on it.
        // Which way a part is read is told by the size that the archive states: a part that is inflated when it is asked for is inflated once.
        let streamed = if is_streamed(self.len_of(name)) { self.bytes_of(name) } else { None };
        let mut result = match streamed {
            Some(bytes) => self.stream_content_part(name, &bytes, is_master, id)?,
            None => self.tree_content_part(name, is_master)?,
        };
        self.master_parts += u64::from(is_master && result.is_some());
        if let Some(parsed) = &mut result {
            self.hold_the_drawings(parsed, is_master, id, units)?;
            parsed.items = items_before.saturating_sub(self.sheets.items_left());
            parsed.cells = cells_before.saturating_sub(self.sheets.cells_left());
        }
        self.remember(key, result.clone());
        Ok(result)
    }

    /// Charges the budgets for one more use of a part that was parsed already.
    fn charge_again(&mut self, parsed: &Parsed) -> Result<(), VsdxError> {
        self.shapes_left =
            self.shapes_left.checked_sub(parsed.shape_count).ok_or(VsdxError::Limit { kind: LimitKind::Shapes, max: self.caps.shapes as u64 })?;
        self.markers = self.markers.saturating_add(parsed.markers);
        self.sheets.charge_cells_again(parsed.cells)?;
        self.take_items(parsed.items)
    }

    /// The part `name` from its tree, which is held while the part is read.
    fn tree_content_part(&mut self, name: &str, is_master: bool) -> Result<Option<Parsed>, VsdxError> {
        let kind = content_kind(is_master);
        let Some(OpenedPart { root, held, sc, kept }) = self.open_part(name, kind)? else {
            return Ok(None);
        };
        let rels = self.content_rels(name)?;
        let mut content = Content::new(name, is_master, &rels, kept);
        for node in &root.children {
            if let Node::El(child) = node {
                let csc = sc.enter(child);
                if let Some(list) = content.list(child, &csc) {
                    self.read_list(&mut content, list, child, &mut Children::of(child), &csc)?;
                    continue;
                }
            }
            self.keep_in_root(&mut content, node)?;
        }
        let parsed = self.finish_content(content, expected_root(kind))?;
        drop(sc);
        self.release_tree(root, held);
        Ok(Some(parsed))
    }

    /// The relationships of the part `name`, for the pictures its shapes name.
    pub(super) fn content_rels(&mut self, name: &str) -> Result<RelMap, VsdxError> {
        match self.rels_of(name) {
            Ok(rels) => Ok(RelMap::new(rels)),
            // A relationships part the package cannot read is warned of; one that is past a budget of the document is the file's end.
            Err(VsdxError::Package(_)) => {
                self.notes.warn("rels_unreadable", || {
                    format!("the relationships of {} are not readable; its pictures are not loaded", name.escape_debug())
                });
                // The part is held as the bytes it is, with the rows it had.
                self.hold_unreadable(&diacraft_opc::name::rels_part_name(name));
                Ok(RelMap::new(diacraft_opc::Rels::default()))
            }
            Err(e) => Err(e),
        }
    }

    /// Reads a list of the root ([`Content::list`]), its attributes in `head` and what stands in it from `children`.
    pub(super) fn read_list(
        &mut self,
        content: &mut Content<'_>,
        list: List,
        head: &El,
        children: &mut Children<'_, '_>,
        csc: &Scope,
    ) -> Result<(), VsdxError> {
        match list {
            List::Shapes => {
                let (shapes, rest) = self.read_shapes(&mut content.ps, head, children, csc, 1, None)?;
                content.parsed.shapes = shapes;
                content.shapes_kept = Some(rest);
            }
            List::Connects => {
                let (connects, rest) = self.read_connects(head, children, csc)?;
                content.parsed.connects = connects;
                content.connects_kept = Some(rest);
            }
        }
        content.typed += 1;
        Ok(())
    }

    /// Keeps a child of the root that is no list of ours, after the lists before it.
    pub(super) fn keep_in_root(&mut self, content: &mut Content<'_>, node: &Node) -> Result<(), VsdxError> {
        let kept = &mut content.root_kept.kept;
        match node {
            Node::El(child) => self.pass_element(kept, content.typed, child),
            other => self.pass_other(kept, content.typed, other),
        }
    }

    /// The part, once all of it is read: what its root (`expected`), its `Shapes` and its `Connects` hold that the model has no field for goes to the page or master that names the part.
    pub(super) fn finish_content(&mut self, content: Content<'_>, expected: &'static str) -> Result<Parsed, VsdxError> {
        let Content { ps, mut parsed, root_kept, shapes_kept, connects_kept, typed: _ } = content;
        parsed.shape_count = ps.shapes;
        parsed.markers = ps.markers;
        self.push_rest(&mut parsed.ext, expected, root_kept)?;
        self.push_rest(&mut parsed.ext, "Shapes", shapes_kept.unwrap_or_default())?;
        self.push_rest(&mut parsed.ext, "Connects", connects_kept.unwrap_or_default())?;
        // The relationships of the part: all but the rows through which a picture was loaded and that say no more than the picture's fields do.
        self.staying(|reader| reader.hold_rows(ps.name, ps.rels.rows(), &ps.derived.ids))?;
        self.finish_derived(ps.derived);
        Ok(parsed)
    }
}

/// What the parsed part `name` is remembered under: a part is read as a master part or as a page part, and the two are not the same read.
pub(super) fn content_key(name: &str, is_master: bool) -> String {
    format!("{}{}", if is_master { "m:" } else { "p:" }, diacraft_opc::name::fold(name))
}

/// The kind of a content part: a master's or a page's.
pub(super) fn content_kind(is_master: bool) -> PartKind {
    if is_master { PartKind::MasterContents } else { PartKind::PageContents }
}
