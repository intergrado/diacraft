//! Which shapes are dimensions: a flip leaves their flags, and their ends go where they are glued.

use diacraft_doc::{CellAddr, RowKey, ShapeRef, SheetRef};

use crate::draw::read::Reader;
use crate::stencil::builtin_of_master;

/// The object type (`User.visObjectType`) that a drawing file holds for a dimension (M12).
const DIMENSION_OBJECT_TYPE: f64 = 105.0;

/// Whether the shape at `at` (its sheet `sheet`) is a dimension: it holds the object type of one, or its master says so, by its name or, for a built-in master, by its id
/// (DiaCraft's own dimension masters hold no object type).
pub(crate) fn is_dimension(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef) -> bool {
    let kind = reader.addr_number(sheet, &CellAddr::in_row("User", None, RowKey::name("visObjectType"), "Value"));
    let says = |text: &str| text.to_ascii_lowercase().contains("dimension");
    let master = reader.doc().shape(at).and_then(|shape| shape.master).and_then(|id| reader.doc().master(id));
    (kind - DIMENSION_OBJECT_TYPE).abs() < 0.5
        || master
            .is_some_and(|m| m.name_u.as_deref().or(m.name.as_deref()).is_some_and(says) || builtin_of_master(m).is_some_and(|spec| says(spec.id)))
}
