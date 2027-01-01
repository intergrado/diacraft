//! The layer of a shape of the file that a save writes as another element: the one its element named, also when no row of the page stands for that name (a layer that LibreOffice writes
//! into every document is no row, and the session knows of none).

use diacraft_doc::{HeldGroup, Shape};

use super::{DEFAULT_LAYER, Layer, PageLayers, ROW_BYTES, first_member};
use crate::write::changes::compare::NewShape;
use crate::write::splice::has_bad_char;
use crate::write::{WriteError, WriteWork};

impl PageLayers {
    /// Keeps the `draw:layer` of the element that `read` was made of, for the new element of the shape `id`. A name that a row stands for is not kept: the session says whether the shape is on that layer still.
    pub(in crate::write) fn keep_of(&mut self, id: u32, read: &Shape, work: &mut WriteWork) -> Result<(), WriteError> {
        let named = held_layer(read);
        let no_row = |name: &&str| *name != DEFAULT_LAYER && self.row_named(name).is_none() && !has_bad_char(name) && !name.contains('\r');
        if let Some(name) = named.filter(no_row) {
            work.hold(ROW_BYTES.saturating_add(name.len() as u64), "memory for the layers of a page")?;
            self.of_elements.insert(id, name.to_owned());
        }
        Ok(())
    }

    /// The layer that `new` is written on: that of its sheet ([`PageLayers::of_shape`]), and for a shape of the file that is on no layer of the session, the one its element named.
    pub(in crate::write) fn of_new(&self, new: &NewShape) -> Layer {
        let sheet = &new.shape.sheet;
        match self.of_elements.get(&new.shape.id).filter(|_| first_member(sheet).is_none()) {
            Some(name) => Layer { name: name.clone(), row: None },
            None => self.of_shape(sheet),
        }
    }
}

/// The `draw:layer` that the element of the shape `read` had, when it had one.
pub(crate) fn held_layer(read: &Shape) -> Option<&str> {
    let held = read.ext.get().map(|data| data.odf.held.as_slice()).unwrap_or_default();
    held.iter().filter(|held| held.group == HeldGroup::Frame).find_map(|held| held.attrs.get("draw:layer"))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/layers/element_layers/tests.rs"]
mod tests;
