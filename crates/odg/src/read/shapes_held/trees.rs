//! The trees that a read holds, among all that it may hold at once ([`Limits::max_held_items`](crate::Limits::max_held_items)).
//!
//! The tree of DiaCraft's document file is held until the read ends, and of the parts of the drawing one at a time. Beside them stands the tree of the data on one shape's style, while it is decoded. What
//! they weigh is known once they are parsed, so a read that is short of memory has for the drawing all that they leave, whether the file is mostly markup or mostly shapes. A read that may hold any
//! number of items weighs none, and counts the most nodes that it held at once ([`ReadWork::tree_nodes`](crate::ReadWork::tree_nodes)) all the same: a save goes by them.

use diacraft_container::xml::{self, El, XmlError, XmlLimits};

use crate::compare::canon::items_of;
use crate::error::OdgError;
use crate::ext::docfile;
use crate::index::TREE_ALONE_BYTES;
use crate::read::{ITEM_BYTES, Reader};

/// What an error calls the data on a shape's style.
const DATA_OF_A_SHAPE: &str = "DiaCraft's data on a shape";

/// The nodes of the trees that are held.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::read) struct Trees {
    document_file: u64,
    /// That of the part being read.
    part: u64,
    /// That of the data read last of a shape's style: it is let go of when the data is decoded, and is counted until the next is parsed.
    data: u64,
    /// The most of those of the part being read, since a child of a page was done last ([`Reader::most_tree_nodes`]).
    most_data: u64,
}

impl Trees {
    /// What they weigh, in items.
    pub(super) fn items(self) -> u64 {
        weight(self.document_file).saturating_add(weight(self.part)).saturating_add(weight(self.data))
    }

    /// The nodes of the document file's and of the part's, with `data` beside them.
    fn nodes_with(self, data: u64) -> u64 {
        self.document_file.saturating_add(self.part).saturating_add(data)
    }
}

impl Reader<'_> {
    /// What the trees held weigh, in items: nothing for a read that may hold any number.
    pub(in crate::read) fn trees_held(&self) -> u64 {
        if self.holds_any_number() { 0 } else { self.shapes.trees.items() }
    }

    /// The most nodes that the tree of the part read next may have. That of the part before it has been let go of.
    pub(in crate::read) fn next_part_nodes(&mut self) -> usize {
        self.shapes.trees = Trees { document_file: self.shapes.trees.document_file, ..Trees::default() };
        self.tree_nodes_left()
    }

    /// The tree `tree` of a part is held until the next part is read.
    pub(in crate::read) fn holds_part(&mut self, tree: &El) {
        self.shapes.trees.part = items_of(tree) as u64;
        self.count_trees();
    }

    /// The tree of `bytes`, a small part of the package (`meta.xml`, `settings.xml`), held until the next part is read.
    pub(in crate::read) fn small_part_tree(&mut self, part: &str, bytes: &[u8]) -> Result<El, OdgError> {
        self.next_part_nodes();
        let limits = self.limits;
        let parsed = self.tree_within(part, bytes, &limits.container.xml)?;
        let (tree, nodes) = parsed.map_err(|error| OdgError::Xml { part: part.to_owned(), error })?;
        self.shapes.trees.part = nodes;
        self.count_trees();
        Ok(tree)
    }

    /// The tree of DiaCraft's document file `bytes`, held until the read ends; `None` for one that `limits` refuse. **One that a read with more room would have ends the read**: without it the drawing
    /// is another one, and nothing would say so.
    pub(crate) fn document_file_tree(&mut self, bytes: &[u8], limits: &XmlLimits) -> Result<Option<El>, OdgError> {
        self.next_part_nodes();
        let Ok((tree, nodes)) = self.tree_within(docfile::PATH, bytes, limits)? else { return Ok(None) };
        self.shapes.trees.document_file = nodes;
        self.count_trees();
        Ok(Some(tree))
    }

    /// The tree of `text`, the data that one attribute of a shape's style holds, which stands beside the trees of the parts while it is decoded; the parser's own refusal for one that is no XML or that
    /// `limits` refuse. **One that a read with more room would have ends the read**, as that of the document file does.
    pub(crate) fn data_tree(&mut self, text: &str, limits: &XmlLimits) -> Result<Result<El, XmlError>, OdgError> {
        self.shapes.trees.data = 0;
        Ok(self.tree_within(DATA_OF_A_SHAPE, text.as_bytes(), limits)?.map(|(tree, nodes)| {
            self.shapes.trees.data = nodes;
            self.shapes.trees.most_data = self.shapes.trees.most_data.max(nodes);
            self.count_trees();
            tree
        }))
    }

    /// The most nodes that were held at once while the child of a page that is done now was read.
    pub(in crate::read) fn most_tree_nodes(&mut self) -> u64 {
        let data = std::mem::take(&mut self.shapes.trees.most_data);
        self.shapes.trees.nodes_with(data)
    }

    /// Counts the nodes that are held now among the most that were held at once.
    fn count_trees(&mut self) {
        let nodes = self.shapes.trees.nodes_with(self.shapes.trees.data);
        self.report.work.tree_nodes = self.report.work.tree_nodes.max(nodes);
    }

    /// The tree of `bytes` within `limits` and within what there is room for, and its nodes: an error when a read with more room would have it, in the words of `part`.
    fn tree_within(&mut self, part: &str, bytes: &[u8], limits: &XmlLimits) -> Result<Result<(El, u64), XmlError>, OdgError> {
        let left = self.tree_nodes_left();
        let within = XmlLimits { max_nodes: limits.max_nodes.min(left), ..limits.clone() };
        match xml::parse_measured(bytes, &within, &mut self.report.work.package) {
            Err(error @ XmlError::TooManyNodes { .. }) if left < limits.max_nodes => Err(OdgError::Xml { part: part.to_owned(), error }),
            parsed => Ok(parsed.map(|(tree, nodes)| (tree, nodes as u64))),
        }
    }

    /// The most nodes that one tree more may have: the cap of every read, and what there is room for beside all that is held.
    fn tree_nodes_left(&self) -> usize {
        let cap = self.limits.max_read_xml_nodes;
        if self.holds_any_number() {
            return cap;
        }
        let left = (self.limits.max_held_items as u64).saturating_sub(self.items_held());
        cap.min(usize::try_from(nodes_within(left)).unwrap_or(usize::MAX))
    }

    fn holds_any_number(&self) -> bool {
        self.limits.max_held_items == usize::MAX
    }
}

/// What a tree of `nodes` weighs, in items.
fn weight(nodes: u64) -> u64 {
    nodes.saturating_mul(TREE_ALONE_BYTES).div_ceil(ITEM_BYTES as u64)
}

/// The most nodes of a tree that weighs no more than `left` items ([`weight`]).
fn nodes_within(left: u64) -> u64 {
    left.saturating_mul(ITEM_BYTES as u64) / TREE_ALONE_BYTES
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/shapes_held/trees/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/read/shapes_held/trees/kani_proofs.rs"]
mod kani_proofs;
