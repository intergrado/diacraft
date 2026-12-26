//! Which shapes of a page a report neither tells nor draws: those whose layers are all hidden or off the paper, and those a print leaves out.

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use crate::draw::Reader;
use crate::draw::layers::{Standing, page_standing};

/// What hides the shapes of one page.
#[derive(Debug, Default)]
pub(super) struct Hidden {
    standing: HashMap<u32, Standing>,
}

impl Hidden {
    /// The layers of the page `page`. A table of more layers than the layer commands read hides nothing, as in the window.
    pub(super) fn on(reader: &Reader<'_>, page: u32) -> Hidden {
        Hidden { standing: page_standing(reader.doc(), page).unwrap_or_default() }
    }

    /// Whether the shape `id`, which stands at `at`, is hidden or left out by a print.
    pub(super) fn holds(&self, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> bool {
        self.standing.get(&id).is_some_and(|standing| standing.hidden || standing.off_paper) || is_non_printing(reader, at)
    }

    /// Whether a print draws the shape `id` although no layer of it is shown: a print goes by a layer's `Print` alone.
    pub(super) fn is_printed_unseen(&self, id: u32) -> bool {
        self.standing.get(&id).is_some_and(|standing| standing.hidden && !standing.off_paper)
    }
}

/// Whether the shape at `at` or a group it is in has `NonPrinting` 1: such a group is left out with its members.
fn is_non_printing(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    (1..=at.path.len()).any(|depth| {
        let holder = ShapeRef { owner: at.owner, path: at.path.iter().take(depth).copied().collect() };
        reader.number(&SheetRef::Shape(holder), "NonPrinting") != 0.0
    })
}
