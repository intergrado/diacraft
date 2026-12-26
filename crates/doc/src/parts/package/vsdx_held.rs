//! What a VSDX package holds at the document level that the model has no other field for.

use super::{Kept, Rel, is_lead};
use crate::sheet::raw::{RawElement, RawNode, local_name};
use std::sync::Arc;

/// The name DiaCraft states as the application that wrote a file (`docProps/app.xml`, `Application`): the writers of the VSDX format set it, and
/// [`package_names_diacraft`] reads it back.
pub const DIACRAFT_APPLICATION: &str = "DiaCraft";

/// One row of `[Content_Types].xml`. Filled by the VSDX reader, written back by the VSDX writer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentTypeRow {
    /// A default for an extension.
    Default {
        /// The extension, without its dot.
        extension: Arc<str>,
        /// The content type.
        content_type: Arc<str>,
    },
    /// An override for one part.
    Override {
        /// The part's name.
        part: Arc<str>,
        /// The content type.
        content_type: Arc<str>,
    },
}

/// What a VSDX package holds at the document level that the model has no other field for. Filled by the VSDX reader, written back by the VSDX writer,
/// carried by the `.odg` writer. `None` on a document that came from no VSDX file, whose window settings nothing set and whose shapes were given no
/// object; **one that holds `windows` and the relationships of such objects alone** is a drawing of no VSDX file (the model
/// holds its settings as the windows part holds them), and holds nothing of a package ([`VsdxHeld::is_of_no_package`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VsdxHeld {
    /// The relationships the writer would not make itself (the package's, the document's, each page's and master's), by source part.
    pub rels: Vec<Rel>,
    /// The content-type rows beyond what the parts need.
    pub content_types: Vec<ContentTypeRow>,
    /// The elements of the properties parts (`core`, `app`) that no field of the properties reads, by element name.
    pub props_rest: Vec<(Arc<str>, Kept)>,
    /// `windows.xml`, whole: the window reads its settings from here ([`crate::WindowFlags`]), and the command that sets them writes them here.
    pub windows: Option<Arc<RawElement>>,
    /// The package holds shape data sets that the reader did not take: their part is held as bytes, and no writer replaces what it holds.
    pub shape_data_sets_unread: bool,
}

impl VsdxHeld {
    /// The text of the `Application` element of the extended properties the package held (`application_of`).
    #[must_use]
    pub fn application(&self) -> Option<String> {
        application_of(&self.props_rest)
    }

    /// Whether the package says DiaCraft wrote it ([`package_names_diacraft`]).
    #[must_use]
    pub(crate) fn names_diacraft(&self) -> bool {
        package_names_diacraft(&self.props_rest)
    }

    /// Whether this holds a windows part and nothing else: no relationship row, no content-type row and no element of a property part. **A model read from a package
    /// never does**: no field says the package's own rows (to the document part and the property parts), so the reader holds them. One that holds a windows part alone
    /// came from no package: its window settings were set in DiaCraft, and the VSDX model writer writes it as a drawing made new, with that windows part.
    pub fn holds_windows_alone(&self) -> bool {
        self.windows.is_some() && self.rels.is_empty() && self.content_types.is_empty() && self.props_rest.is_empty() && !self.shape_data_sets_unread
    }

    /// Whether the drawing that holds this came from no package: it holds at most a windows part and the relationships of the objects that came to its shapes with a paste. The rows of a package's own
    /// lead to its document part, its pages and its property parts, and none of these is a lead ([`is_lead`]). **One that holds neither** is what a package with nothing beside the model leaves, so
    /// its drawing came from one.
    pub fn is_of_no_package(&self) -> bool {
        let holds_one_of_the_two = self.windows.is_some() || !self.rels.is_empty();
        let holds_no_other = self.content_types.is_empty() && self.props_rest.is_empty() && !self.shape_data_sets_unread;
        holds_one_of_the_two && holds_no_other && self.rels.iter().all(|row| is_lead(&row.kind))
    }

    /// This with `rels` and `content_types` in place of its own; `None` when nothing is left of what it held. A package that was read leaves at least the row to its document part,
    /// so only a drawing of no package comes to that: the last object that a paste gave it went, and it holds nothing of a package again.
    pub fn left_with(&self, rels: Vec<Rel>, content_types: Vec<ContentTypeRow>) -> Option<Arc<VsdxHeld>> {
        let left = VsdxHeld { rels, content_types, ..self.clone() };
        (left != VsdxHeld::default()).then(|| Arc::new(left))
    }

    /// Whether this holds relationships, or nothing.
    pub fn holds_relationships_alone(&self) -> bool {
        self.windows.is_none() && self.content_types.is_empty() && self.props_rest.is_empty() && !self.shape_data_sets_unread
    }
}

/// The text of the `Application` element among `props_rest`, what the property parts of a package hold beside the fields of the model (the reader gives the element to no field), whatever
/// prefix the file gave it. `None` when the package held no such element. Cut to 64 characters, as the read's report is (`ReadReport::application`).
fn application_of(props_rest: &[(Arc<str>, Kept)]) -> Option<String> {
    let (_, kept) = props_rest.iter().find(|(name, _)| &**name == "Properties")?;
    kept.kept.iter().find_map(|placed| match &placed.node {
        RawNode::Element(e) if local_name(&e.name) == "Application" => Some(e.text().trim().chars().take(64).collect()),
        _ => None,
    })
}

/// Whether `props_rest` says DiaCraft wrote the package: its `Application` is [`DIACRAFT_APPLICATION`] (white space round it is none), as the extended properties of every file the VSDX writers
/// make say. A reader that has not made the document's [`VsdxHeld`] asks this of what it holds.
#[must_use]
pub fn package_names_diacraft(props_rest: &[(Arc<str>, Kept)]) -> bool {
    application_of(props_rest).is_some_and(|name| name.trim() == DIACRAFT_APPLICATION)
}
