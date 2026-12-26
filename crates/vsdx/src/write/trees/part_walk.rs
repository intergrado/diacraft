//! A walk over a page or master part, in the words of a save.

use std::ops::Range;

use diacraft_container::xml::{ParseOptions, PullLimits, Step, Walk, XmlText};
use diacraft_opc::XmlError;
use diacraft_opc::xml::{El, XmlLimits};

use crate::VsdxError;
use crate::limits::MAX_PART_ITEMS;
use crate::write::{R, WriteError};

/// A walk over a page or master part ([`Walk`]): it counts what it passes, and a fault of the part is the refusal that a tree of it gives ([`super::parts::Tree::parse`]).
pub(in crate::write) struct PartWalk<'t> {
    walk: Walk<'t>,
    part: &'t str,
    items: usize,
}

impl<'t> PartWalk<'t> {
    /// Begins the walk over the part `part`, of the text `text` ([`text_of`]). Each step is held to the items of a tree, and the whole part to those that the reader takes of
    /// one ([`MAX_PART_ITEMS`]).
    pub(in crate::write) fn new(part: &'t str, text: &'t XmlText<'_>) -> PartWalk<'t> {
        let limits = PullLimits { xml: XmlLimits::default(), max_document_nodes: MAX_PART_ITEMS };
        PartWalk { walk: text.walk(&limits, ParseOptions::default()), part, items: 0 }
    }

    /// Whether what is walked over has a place in the bytes of the part: a part in UTF-16 is decoded, and its text has none.
    pub(in crate::write) fn has_places(&self) -> bool {
        self.walk.span().is_some()
    }

    /// The next step and its place in the bytes of the part (the empty one when the part has no places), or `None` once the root has ended. `open` says which elements
    /// are opened, as for [`Walk::next`].
    pub(in crate::write) fn next(&mut self, open: impl FnMut(&El, usize) -> bool) -> R<Option<(Step, Range<usize>)>> {
        let step = self.walk.next(open).map_err(|error| fault(self.part, error))?;
        self.items = self.items.saturating_add(self.walk.last_items());
        Ok(step.map(|step| (step, self.walk.span().unwrap_or_default())))
    }

    /// Reads what follows the root, and refuses what a tree would.
    pub(in crate::write) fn finish(&mut self) -> R<()> {
        self.walk.finish().map_err(|error| fault(self.part, error))
    }

    /// The items of the steps so far, as the limits count them.
    pub(in crate::write) fn items(&self) -> usize {
        self.items
    }
}

/// The text of the part `part`.
pub(in crate::write) fn text_of<'b>(part: &str, bytes: &'b [u8]) -> R<XmlText<'b>> {
    XmlText::new(bytes).map_err(|error| fault(part, error))
}

/// The refusal of a save into a file whose part `part` is no XML.
pub(in crate::write) fn fault(part: &str, error: XmlError) -> WriteError {
    WriteError::Original(VsdxError::Xml { part: part.to_owned(), error })
}
