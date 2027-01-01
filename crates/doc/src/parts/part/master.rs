//! A master: a row of the masters index with its page sheet and the shapes of its part.

use super::{Connects, MasterMark, leave_package_ext};
use crate::parts::package::{Ext, Kept};
use crate::parts::shape::ShapeList;
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs};
use std::sync::Arc;

/// A master: a row of the masters index with its page sheet and the shapes of its part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Master {
    /// `ID`: 0 is allowed (R19 of the same spec). Unique within the document.
    pub id: u32,
    pub name: Option<Arc<str>>,
    pub name_u: Option<Arc<str>>,
    /// `UniqueID`: the GUID naming the master in this drawing.
    pub unique_id: Option<Arc<str>>,
    /// `PatternFlags`, read by its bits: 1 a line pattern, 2 a line end, 4 a fill pattern; the other bits say how it covers, and are kept.
    pub pattern_flags: Option<u32>,
    /// The `r:id` of the `Rel` naming the master's part, kept for the writer. `None` for a master with no part.
    pub rel_id: Option<Arc<str>>,
    /// `Icon`: base64 text, verbatim, unused by a viewer.
    pub icon: Option<Arc<str>>,
    /// The master's `PageSheet`.
    pub sheet: Arc<Sheet>,
    /// The shapes of the master part. Usually one top-level shape; a master with two or more is passed to an instance as
    /// members. Their `Master` and `MasterShape` are not read: a master step is one level.
    pub shapes: ShapeList,
    pub connects: Connects,
    /// `BaseID`, `MatchByName`, `IsCustomName`, `IsCustomNameU`, `IconSize`, `Prompt`, `Hidden`, `IconUpdate`, `AlignName`,
    /// `MasterType`, and any other attribute.
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// The VSDX elements and unknown `.diacraft` content the master had no slot for (its ODF side is empty). Filled by the VSDX and `.diacraft` readers.
    pub ext: Ext<Kept>,
    /// The name of the master's part, beside [`Master::rel_id`]: see [`Page::part_name`](crate::parts::part::Page::part_name).
    pub part_name: Option<Arc<str>>,
    /// Which master it is, whatever number it has ([`MasterMark`]). In no file.
    pub mark: MasterMark,
}

impl Master {
    /// Whether the master is kept out of the user interface: its `Hidden` is 1 or true. It stays in the file.
    pub fn hidden(&self) -> bool {
        matches!(self.raw.get("Hidden"), Some("1" | "true"))
    }

    /// The master as a part of another drawing's package: it names no part and no relationship of the package it was read from (`part_name`, `rel_id`, what the `Rel` of its row held, and
    /// what the root of its part held: the spelling of the package it came from), and the package of the drawing it goes to gives it its own, so that two masters never name one part. What is
    /// the master's own stays: the nodes its `Shapes` and its `Connects` hold beside the shapes and the rows (unknown content survives, AGENTS.md; an `.odg` carries them in its document file,
    /// so a second save of the drawing it goes to is no edit), whether its row had a `PageSheet`, and **the prefixes the root of its part declared** (`xmlns:` and nothing else
    /// of the root): an attribute or an element kept below the root may be in one of them, and a part written without its declaration would not be XML a reader of namespaces takes.
    pub fn leave_package(&mut self) {
        self.rel_id = None;
        self.part_name = None;
        leave_package_ext(&mut self.ext, "MasterContents");
    }
}
