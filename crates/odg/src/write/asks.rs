//! What the engine's save check asks of the writer about what it writes anew.

use crate::read::values::names::Ns;

#[cfg(doc)]
use super::WriteOptions;

/// Whether the held value `held` is the record of an extrusion whose effect cells `sheet` has changed since the read: the writer writes the extrusion from the cells, and the save check does
/// not ask for what the record says.
pub fn is_stale_extrusion(held: &diacraft_doc::Held, sheet: &diacraft_doc::Sheet) -> bool {
    is_extrusion_record(held) && held.stamp != crate::read::HeldValue::Extrusion.stamp(sheet)
}

/// Whether a save of the model writes the geometry element `shape` holds of its file with other extrusion attributes than it had: the save check then compares the element without them
/// (the effect cells are compared). `shown` and `before` are what the shape shows of the effect cells now and as the file was read ([`WriteOptions::shown_effects`]).
pub fn remakes_extrusion(shape: &diacraft_doc::Shape, shown: Option<&diacraft_doc::Sheet>, before: Option<&diacraft_doc::Sheet>) -> bool {
    super::splice::shapes::extrude::remakes(shape, shown, before)
}

/// Whether the held value `held` is the record of an extrusion ([`is_stale_extrusion`] asks it of the shape's own cells; a save check asks it of every shape that shows a bevel or a turn it does not
/// hold).
pub fn is_extrusion_record(held: &diacraft_doc::Held) -> bool {
    held.group == diacraft_doc::HeldGroup::Geometry && held.attrs.get(crate::read::EXTRUSION_HELD).is_some()
}

/// Whether the attribute `name` (with ODF's conventional prefix) of a custom shape's geometry element is one the effect cells make.
pub fn is_extrusion_attribute(name: &str) -> bool {
    name.split_once(':').is_some_and(|(prefix, local)| {
        crate::extrusion::made_names().any(|(ns, l)| l == local && prefix == if ns == Ns::Dr3d { "dr3d" } else { "draw" })
    })
}

/// A connector's `svg:d` moved down the page by `by` hundredths of a millimetre, as a save that changes the page's height moves the path of a connector no edit touched
/// (`splice::shapes::route::shifted`): `None` for a path the writer cannot place, which a save keeps as it is and says so. **Public for the `odg_write` fuzz target only**, which
/// holds a save to it byte for byte; no part of the crate's interface.
#[doc(hidden)]
pub fn shifted_path(path: &str, by: f64) -> Option<String> {
    super::splice::shapes::route::shifted(path, by)
}
