//! Which kinds of the data that only DiaCraft's document file and its entries carry a drawing holds, and how two drawings differ in them.

use std::sync::Arc;

use diacraft_doc::{Document, Page, Part, Style, is_macro_part};

use super::{build_items, document_fp, rides};
use crate::ext::shell;

/// A kind of data a drawing holds that ODF cannot say, in the order a note names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataKind {
    /// The shape data sets of the drawing.
    ShapeDataSets,
    /// The data sets with their rows and the links of shapes to them.
    LinkedData,
    /// The rule sets and the issues of diagram validation.
    DiagramRules,
    /// The custom properties of the other formats.
    CustomProperties,
    /// What the pages keep that no ODF markup says.
    PageData,
    /// What the style sheets keep that no ODF markup says.
    StyleData,
    /// What the document keeps that no ODF markup says.
    DocumentData,
    /// The parts of the other formats.
    KeptParts,
}

impl DataKind {
    /// Every kind, in the order a note names them.
    pub const ALL: [DataKind; 8] = [
        DataKind::ShapeDataSets,
        DataKind::LinkedData,
        DataKind::DiagramRules,
        DataKind::CustomProperties,
        DataKind::PageData,
        DataKind::StyleData,
        DataKind::DocumentData,
        DataKind::KeptParts,
    ];

    /// What a note calls the kind.
    pub fn words(self) -> &'static str {
        match self {
            DataKind::ShapeDataSets => "the shape data sets",
            DataKind::LinkedData => "the linked data",
            DataKind::DiagramRules => "the diagram rules",
            DataKind::CustomProperties => "the custom properties",
            DataKind::PageData => "the page data",
            DataKind::StyleData => "the style data",
            DataKind::DocumentData => "the document data",
            DataKind::KeptParts => "the kept parts",
        }
    }

    /// Whether `doc` holds something of the kind that `base` does not. A value comparison: no tree is built. **With `drop_macros` the parts of a macro project are none of it**: the save leaves
    /// them out ([`build`](super::build)), so a drawing that holds one, saved into a file a save made without it, holds what the file holds.
    pub(crate) fn differs(self, doc: &Document, base: &Document, drop_macros: bool) -> bool {
        match self {
            DataKind::ShapeDataSets => doc.shape_data_sets != base.shape_data_sets,
            DataKind::LinkedData => doc.data_sets != base.data_sets,
            DataKind::DiagramRules => doc.validation != base.validation,
            DataKind::CustomProperties => build_items::carried_properties(doc) != build_items::carried_properties(base),
            DataKind::PageData => page_shells(doc) != page_shells(base),
            DataKind::StyleData => style_shells(doc) != style_shells(base),
            DataKind::DocumentData => shell::document_shell(doc) != shell::document_shell(base),
            DataKind::KeptParts => riding_parts(doc, drop_macros) != riding_parts(base, drop_macros),
        }
    }
}

fn riding_parts(doc: &Document, drop_macros: bool) -> Vec<Arc<Part>> {
    doc.parts.iter().filter(|p| rides(p) && !(drop_macros && is_macro_part(p))).cloned().collect()
}

fn page_shells(doc: &Document) -> Vec<(Arc<str>, Option<Page>)> {
    doc.pages.iter().map(|p| (Arc::clone(&p.name), shell::page_shell(p))).collect()
}

fn style_shells(doc: &Document) -> Vec<Option<Style>> {
    doc.styles.iter().map(|s| shell::style_shell(s)).collect()
}

/// Whether the document's item is to be written again though what it holds is the file's: its stamp is of the title and the properties, and a read drops an item whose stamp is of others.
pub(crate) fn restamped(doc: &Document, base: &Document) -> bool {
    document_fp(doc) != document_fp(base) && shell::document_shell(doc).is_some()
}

/// Whether the model holds what the baseline held of everything the items carry but the groups' (which are compared with the entries of the pages): the document's shell under the same stamp, the
/// parts and the custom properties of the other formats, and the shells of the pages and the styles: no kind of [`DataKind::ALL`] [differs](DataKind::differs).
pub(crate) fn same(doc: &Document, base: &Document, drop_macros: bool) -> bool {
    !DataKind::ALL.into_iter().any(|kind| kind.differs(doc, base, drop_macros)) && !restamped(doc, base)
}
