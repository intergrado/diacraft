//! What a copy has of its shape that stands in no cell: its links to data, what the simulation says of it and the settings of other programs that its rows name.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;

use super::{Clipboard, Contents, PasteRoute};
use crate::draw::{Problem, data_linking};
use crate::solutions::process::settings;
use crate::solutions::process::simulation::{carry, follow};

impl Clipboard {
    /// This copy for a paste into a master's window, which puts its shapes on no page of the drawing: it takes nothing of a simulation and no settings of other programs,
    /// and says nothing of them.
    pub(crate) fn for_a_master_window(&self) -> Clipboard {
        let contents = Contents { in_master_window: true, ..(*self.contents).clone() };
        Clipboard { contents: Arc::new(contents), ..self.clone() }
    }
}

/// Gives the copies of a paste on page `page` the links of their shapes to data and their values in the simulation: those of a duplicate or a move in this drawing, and
/// those a paste brings to the scenarios of the same names. A paste also brings the settings of other programs that their rows name. What it left out goes to
/// `notes`. `copies` holds for each time the shapes were copied the number of the copy of each.
pub(super) fn give(
    doc: &mut Document,
    page: u32,
    c: &Contents,
    route: PasteRoute,
    copies: &[HashMap<u32, u32>],
    notes: &mut Vec<String>,
) -> Result<(), Problem> {
    for ids in copies {
        data_linking::paste_links(doc, page, &c.links, ids);
    }
    if c.in_master_window {
        return Ok(());
    }
    // The shapes that these two copy are in the drawing as they were copied. A paste is of shapes that may have changed since, or are another drawing's: it takes what the copy holds.
    match route {
        PasteRoute::Paste => {
            carry::paste(doc, page, &c.from, c.page, c.foreign.is_some(), copies, notes)?;
            settings::carry::paste(doc, page, &c.from, c.foreign.is_some(), copies, notes)
        }
        PasteRoute::Duplicate | PasteRoute::Transfer { .. } if c.foreign.is_none() => follow::copy_shapes(doc, c.page, page, copies),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/beside_cells/tests.rs"]
mod tests;
