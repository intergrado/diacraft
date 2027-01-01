//! The dashes and markers of `office:styles`, read by name: the first of a name wins.

use crate::read::styling::props::{MarkBox, own_marker};
use diacraft_container::xml::El;

use super::super::super::marker;
use super::{Dash, StyleSet};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::names::{Names, Ns};

impl StyleSet {
    /// Reads a `draw:stroke-dash`.
    pub(super) fn add_dash<'t>(&mut self, r: &mut Reader, names: &Names<'t>, el: &'t El) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Draw, "name") else { return Ok(()) };
        // Each style-level thing is charged where it is read: one item, and its strings' bytes.
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        let dash = Dash::of(name, |local| attrs.peek(Ns::Draw, local));
        if let std::collections::hash_map::Entry::Vacant(slot) = self.dashes.entry(name.to_owned()) {
            slot.insert(self.dash_list.len());
            self.dash_list.push(dash);
        }
        Ok(())
    }

    /// Reads a `draw:marker`: its name, and the line end that stands in for it.
    pub(super) fn add_marker<'t>(&mut self, r: &mut Reader, names: &Names<'t>, el: &'t El) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Draw, "name") else { return Ok(()) };
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        if !self.markers.contains_key(name) {
            // The outline is measured once for each marker; its points are the work, charged as items.
            let (stand, points) = marker::stand_in(attrs.peek(Ns::Svg, "d"));
            r.path_units(points);
            r.take_items(points)?;
            // The view box of a marker of DiaCraft's own says which spread its widths are written with.
            let mark_box = own_marker(name).map_or(MarkBox::Unsaid, |n| MarkBox::of(n, attrs.peek(Ns::Svg, "viewBox")));
            self.markers.insert(name.to_owned(), (stand, mark_box));
        }
        Ok(())
    }
}
