//! What a flat drawing keeps of DiaCraft's document file: `document`, a second child of `office:document` in DiaCraft's namespace.
//!
//! The element has the form and the version of the file ([`docfile`]) and holds the items that need no entry of a package beside them
//! ([`items::build_items::without_entries`]). The code that writes, reads and judges them in a package does so here too. An element of another version is
//! kept as it is and not read, and a child this build does not know keeps its place.

use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::xml::{self, El, Node};
use diacraft_doc::{Document, SharedVec};

use super::body::{self, Sc};
use super::docfile::read_check::{WORDS_READER_REFUSES, refusal};
use super::docfile::{self, VERSION};
use super::items::{self, DataKind};
use super::{names, shell};
use crate::error::OdgError;
use crate::limits::Limits;
use crate::read::Reader;
use crate::write::{WriteError, WriteWork};

/// The local name that tells the element from DiaCraft's own data, the other child in its namespace.
pub(crate) const NAME: &str = "document";

/// The kinds of data the element holds: every kind but the parts, whose bytes are entries of a package.
const HELD: [DataKind; 7] = [
    DataKind::ShapeDataSets,
    DataKind::LinkedData,
    DataKind::DiagramRules,
    DataKind::CustomProperties,
    DataKind::PageData,
    DataKind::StyleData,
    DataKind::DocumentData,
];

/// The words of the refusal of a file whose element gives DiaCraft's usual prefix to another namespace.
const WORDS_PREFIX: &str = "DiaCraft's document element of a flat drawing gives DiaCraft's prefix to another namespace";

/// Reads `element` over `doc`, whose pages, styles, title and properties are the markup's. `outer` is the scope the element stands in.
pub(crate) fn read(r: &mut Reader<'_>, doc: &mut Document, element: &El, outer: &Sc) -> Result<(), OdgError> {
    if element.attr("version") != Some(VERSION) {
        r.report.carry.other_version = true;
        r.keep("flat_document");
        r.not_kept("container_markup", 1);
        r.warn_once("diacraft_version", || {
            "DiaCraft's data in this flat drawing is of a version this build does not read: a save keeps it as it is, and it is not read".to_owned()
        });
        return Ok(());
    }
    docfile::counted(r, |r| {
        r.saw_element();
        r.take_items(1 + element.attrs.len())?;
        items::read_early(r, doc, element, outer)?;
        items::read_late(r, doc, element, outer, None)
    })
}

/// Whether the element for `doc` says something else than the one for `base`, what the file reads as.
pub(crate) fn differs(doc: &Document, base: &Document) -> bool {
    HELD.into_iter().any(|kind| kind.differs(doc, base, false)) || items::restamped(doc, base)
}

/// The element for `doc` as XML text, which declares its own namespace. `old` is the element of the file: its attributes and the children this build does not know are kept. `None` when nothing
/// is to be held. The memory of the trees is held before they are made. An element that the reader would refuse is refused in words, and none is ever cut short.
pub(crate) fn text(doc: &Document, old: Option<&[u8]>, limits: &Limits, work: &mut WriteWork) -> Result<Option<String>, WriteError> {
    let figures = crate::figures::of(&held_alone(doc));
    work.charge_steps(usize::try_from(figures.steps).unwrap_or(usize::MAX))?;
    let bytes = body::tree_bytes(&figures, 0);
    work.hold(bytes, docfile::WORDS_MEMORY)?;
    let made = tree(doc, old, limits, work).and_then(|root| root.map(|root| written(&root, doc, limits, work)).transpose());
    work.release(bytes);
    made
}

/// The element of a drawing that has nothing for it.
pub(crate) fn empty() -> String {
    format!("<{0}:{NAME} xmlns:{0}=\"{1}\" version=\"{VERSION}\"/>", body::P, names::URN)
}

/// A document of what the element holds of `doc` and nothing else, for its figures.
fn held_alone(doc: &Document) -> Document {
    let mut alone = shell::document_shell(doc).unwrap_or_else(Document::empty);
    Arc::make_mut(&mut alone.props).custom = items::build_items::carried_properties(doc);
    alone.validation = Arc::clone(&doc.validation);
    alone.shape_data_sets = Arc::clone(&doc.shape_data_sets);
    alone.data_sets = Arc::clone(&doc.data_sets);
    alone.pages = SharedVec::from_vec(doc.pages.iter().filter_map(|page| shell::page_shell(page)).map(Arc::new).collect());
    alone.styles = SharedVec::from_vec(doc.styles.iter().filter_map(|style| shell::style_shell(style)).map(Arc::new).collect());
    alone
}

/// The tree of the element: the items of `doc`, where the element of the file (`old`) has the first of its own, else after its last child. `None` when no element is in it.
fn tree(doc: &Document, old: Option<&[u8]>, limits: &Limits, work: &mut WriteWork) -> Result<Option<El>, WriteError> {
    let wanted = items::build_items::without_entries(doc)?.into_iter().map(Node::El);
    let declaration = format!("xmlns:{}", body::P);
    let attrs = vec![(declaration.clone(), names::URN.to_owned()), ("version".to_owned(), VERSION.to_owned())];
    let mut root = El { name: format!("{}:{NAME}", body::P), attrs, children: Vec::new() };
    let Some(bytes) = old else {
        root.children.extend(wanted);
        return Ok((!root.children.is_empty()).then_some(root));
    };
    // (The tree of the file's element is a part of the one that the read of the file held, which the memory of the save counts.)
    work.charge_scan(bytes.len(), limits)?;
    let parsed = xml::parse_measured(bytes, &limits.container.xml, &mut Work::default());
    let (old, held) = parsed.map_err(|_| WriteError::Unsupported(WORDS_READER_REFUSES))?;
    work.refund_tree_items(held as u64);
    let sc = inside(&old);
    for (name, value) in old.attrs {
        if name == declaration && value != names::URN {
            return Err(WriteError::Unsupported(WORDS_PREFIX));
        }
        if name != declaration && name != "version" {
            root.attrs.push((name, value));
        }
    }
    let own =
        |node: &Node| matches!(node, Node::El(e) if sc.enter(e).is(e, items::ITEM) && e.attr("of").is_some_and(items::build_items::is_kept_flat));
    root.children = old.children;
    let at = root.children.iter().position(own).unwrap_or(root.children.len());
    let mut after = root.children.split_off(at);
    after.retain(|node| !own(node));
    root.children.extend(wanted);
    root.children.append(&mut after);
    Ok(root.children.iter().any(|node| matches!(node, Node::El(_))).then_some(root))
}

/// The scope inside the element of the file, which was found by its namespace: the root of the drawing may be what binds its prefix, so the binding is made here.
fn inside(element: &El) -> Sc {
    let binding = (diacraft_doc::namespace_attribute(&element.name), names::URN.to_owned());
    let outer = El { name: String::new(), attrs: vec![binding], children: Vec::new() };
    Sc::empty().enter(&outer).enter(element)
}

/// The text of the element `root` for `doc`. The reader is asked first what it says to it, within what the rest of the drawing leaves of its items, its tree and its depth.
fn written(root: &El, doc: &Document, limits: &Limits, work: &mut WriteWork) -> Result<String, WriteError> {
    let words = WriteError::Unsupported;
    let (widest, nodes, depth) = docfile::measure(root);
    if widest > limits.container.xml.max_attr_bytes {
        return Err(words("a document file with a name or a value too long for an attribute of the file"));
    }
    // The element stands one level under the root of the drawing.
    if depth.saturating_add(1) > limits.container.xml.max_depth {
        return Err(words("a document file nested deeper than the reader parses it"));
    }
    work.charge_tree_items(nodes as u64, limits)?;
    reads(root, doc, limits, work)?;
    let mut bytes = Vec::new();
    xml::write_element(&mut bytes, root).map_err(|_| words("a document file with a character XML cannot hold"))?;
    if bytes.len() > docfile::MOST_BYTES {
        return Err(words(docfile::WORDS_MORE_THAN_THE_FILE_HOLDS));
    }
    work.charge_copy(bytes.len(), limits)?;
    String::from_utf8(bytes).map_err(|_| WriteError::SelfCheck("DiaCraft's document element of a flat drawing is no text".to_owned()))
}

/// Reads the element as the reader of the file will, with the items that the rest of the file leaves it, and asserts that no item of it is left out.
fn reads(root: &El, doc: &Document, limits: &Limits, work: &WriteWork) -> Result<(), WriteError> {
    let rest = work.baseline_read.items.saturating_sub(work.baseline_read.docfile_items);
    let room = (limits.max_items as u64).saturating_sub(rest);
    let scoped = Limits { max_items: usize::try_from(room).unwrap_or(usize::MAX), ..limits.clone() };
    let mut r = Reader::new(&scoped);
    read(&mut r, &mut doc.clone(), root, &Sc::empty()).map_err(|e| refusal(e, room))?;
    let carry = r.report.carry;
    if carry.left_out > 0 || carry.stale > 0 {
        return Err(WriteError::SelfCheck("DiaCraft's document element of a flat drawing does not read as the drawing holds it".to_owned()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/flat_document/tests.rs"]
mod tests;
