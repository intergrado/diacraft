//! What an item says of a shape that stands for a master's, before it is in the shape's data.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Section, Shape};

use super::{GEOMETRY, is_outline};
use crate::ext::as_master::{AsMaster, SectionWay};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::ext::section_twins;

/// An item, and the sections of the shape that it says are the master's.
pub(crate) struct SaidItem {
    pub(super) item: AsMaster,
    pub(super) held: Vec<Arc<Section>>,
}

impl SaidItem {
    /// Puts the item into the tier 2 of `shape`, and takes out of it the sections the item says and what of the outline `gone` says is gone. Every other outline of the shape is carried whole: a read of
    /// an item takes nothing from the markup's outline, not even one that the markup says.
    pub(crate) fn put(self, t: &mut Tier2, shape: &Shape, gone: &mut Vec<Gone>) {
        let named: HashSet<Option<u32>> = self.item.sections.iter().map(SectionWay::ix).collect();
        t.sections.retain(|section| !is_outline(section) || !named.contains(&section.ix));
        let rest = shape.sheet.sections.iter().filter(|section| is_outline(section) && !named.contains(&section.ix));
        section_twins::put_over(&mut t.sections, rest.cloned().collect());
        gone.retain(|gone| !matches!(gone, Gone::Section(key) if key.name.as_str() == GEOMETRY));
        t.as_master = Some(self.item);
        t.of_master = self.held;
    }
}
