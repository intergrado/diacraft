//! Which shapes of a page its layers hide, so that the file leaves them out.

use std::collections::HashMap;

use diacraft_doc::{Document, Shape, ShapeRef, SheetRef};

use crate::draw::layers::{MemberBudget, read_layers, shape_layers_worked};
use crate::draw::{Problem, Reader};

/// The layers of one page.
pub(super) struct Layers {
    /// Whether each layer is shown, by its number. Empty for a page that hides none.
    is_shown: HashMap<u32, bool>,
    budget: MemberBudget,
}

impl Layers {
    pub(super) fn read(doc: &Document, page: u32) -> Result<Layers, Problem> {
        let table = read_layers(doc, page)?;
        let hides_one = table.iter().any(|layer| !layer.visible);
        let is_shown = if hides_one { table.iter().map(|layer| (layer.ix, layer.visible)).collect() } else { HashMap::new() };
        Ok(Layers { is_shown, budget: MemberBudget::default() })
    }

    /// Whether the shape `shape`, which is at `at`, is on layers of the page and all of them are hidden. One on no layer is drawn, and a member of a group goes by its own layers.
    pub(super) fn hide(&mut self, reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> Result<bool, Problem> {
        if self.is_shown.is_empty() {
            return Ok(false);
        }
        let listed = shape_layers_worked(reader.worked(), || SheetRef::Shape(at.clone()), shape, &mut self.budget)?;
        let mut known = listed.iter().filter_map(|layer| self.is_shown.get(layer)).peekable();
        Ok(known.peek().is_some() && !known.any(|is_shown| *is_shown))
    }
}
