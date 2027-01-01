//! The ids that the shapes of a page hold, by which a connector names them.

use std::collections::HashMap;

use super::{Editor, Names, WriteError};
use crate::read::values::names::Ns;
use crate::write::WriteWork;
use crate::write::markup::scan::{ScanPage, ScanShape, Scopes};
use crate::write::splice::attrs::TagEdit;

impl Editor<'_, '_> {
    /// [`id_on`] of the element `ord` of the page.
    pub(super) fn id_of(&mut self, scan: &ScanPage, ord: u32) -> Result<Option<String>, WriteError> {
        let shape = scan.shape(ord).ok_or(WriteError::Mismatch("a shape the connector names is not in the part"))?;
        id_on(self.bytes, shape, &mut self.scopes, self.work)
    }

    /// The ordinal of the first shape element of the page, in the reader's order, whose `xml:id` (else `draw:id`) is `id`: what the reader resolves a connector's
    /// reference to. A shape that the save takes away holds no id in the file made. The page's ids are read once, into `names`, the first time one is asked (one look at each shape's start tag,
    /// counted as the others are).
    pub(super) fn first_holder(&mut self, scan: &ScanPage, id: &str, names: &mut Names<'_>) -> Result<Option<u32>, WriteError> {
        if names.holders.is_none() {
            let mut first: HashMap<String, u32> = HashMap::new();
            first
                .try_reserve(scan.shapes.len())
                .map_err(|_| WriteError::Limit { what: "memory for the ids of a page's shapes", max: scan.shapes.len() as u64 })?;
            for at in 0..scan.shapes.len() {
                let ord = u32::try_from(at + 1).unwrap_or(u32::MAX);
                if !names.gone.contains(&ord)
                    && let Some(name) = self.id_of(scan, ord)?
                {
                    first.entry(name).or_insert(ord);
                }
            }
            names.holders = Some(first);
        }
        Ok(names.holders.as_ref().and_then(|first| first.get(id).copied()))
    }
}

/// The id of the shape element `shape` that a connector names it by, read from its tag: `xml:id`, else `draw:id`, **by the name the reader gives it** (a literal tab or
/// line break is a space, [`TagEdit::read_text`]), which is the name a reference must hold for the reader to find the shape.
pub(in crate::write) fn id_on(bytes: &[u8], shape: &ScanShape, scopes: &mut Scopes, work: &mut WriteWork) -> Result<Option<String>, WriteError> {
    let tag = TagEdit::new(bytes, shape.open, shape.scope, work)?;
    let at = tag.find(scopes, Ns::Xml, "id", work).or_else(|| tag.find(scopes, Ns::Draw, "id", work));
    Ok(at.map(|a| tag.read_text(a)))
}
