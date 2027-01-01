//! The drag law of an arm of a backbone: dropped on a shape, the handle glues to that shape's centre and follows it. The drawing of the arms is
//! the builder's (`family_network::arms`).

use diacraft_doc::RowKey;
use serde_json::Value;

use super::frame::held_on;

/// Each backbone and how many arms it has: its first `Control` rows, `Row_1` and on.
const ARMS: [(&str, usize); 5] = [
    ("network.ethernet", 64),
    ("network.ring-network", 64),
    ("network-3d.ethernet", 64),
    ("network-3d.ring-network", 64),
    ("network-locations-3d.cloud", 8),
];

/// The number of the arm the row `row` (`Row_1` and on) is, if it is one of the master's arms.
fn arm_of(master: &str, row: &str) -> Option<usize> {
    let count = ARMS.iter().find(|(id, _)| *id == master)?.1;
    let n: usize = row.strip_prefix("Row_")?.parse().ok()?;
    let at = n.checked_sub(1)?;
    (at < count).then_some(at)
}

/// Whether the place `p` is inside the four corners `c` (a convex quadrilateral, in either turn).
pub(crate) fn inside(c: &[(f64, f64); 4], p: (f64, f64)) -> bool {
    let mut sign = 0.0_f64;
    for k in 0..4 {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        if cross.abs() < 1.0e-12 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    sign != 0.0
}

/// The writes of the drag of an arm of a backbone that ends on another shape: the handle's `X` and `Y` read that shape's centre, carried into the backbone's frame. `None`
/// for a row that is no arm, a master that has none, and a drag that ends on no shape (the generic drag then moves the handle).
pub(super) fn arm_writes(master: &str, doc: &diacraft_doc::Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Value> {
    // Only the arms of the backbones have this law; the handle is found by the name of its row, which a deleted row before it does not change.
    arm_of(master, row)?;
    let controls = crate::draw::controls::controls_of(doc, page, id).ok()?;
    let key = RowKey::name(row);
    let handle = controls.handles.iter().find(|h| h.row == key)?;
    let target = (handle.local.0 + delta.0, handle.local.1 + delta.1);
    if !(target.0.is_finite() && target.1.is_finite()) {
        return None;
    }
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id)?;
    let reader = crate::draw::Reader::new(doc);
    let point = reader.to_page(&at, target);
    let page_shapes = doc.pages.iter().find(|p| p.id == page)?;
    // The shape on top that holds the place: the last one drawn, not the backbone, not a line (a line's ends may be its master's, as a file holds them).
    // Each is read where it stands in the page's list: the page is not searched again for it.
    let other = page_shapes.shapes.iter().enumerate().rev().filter(|(_, s)| s.id != id).find(|(index, _)| {
        let Ok(index) = u32::try_from(*index) else { return false };
        let place = diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(page), index);
        !reader.is_one_d(&diacraft_doc::SheetRef::Shape(place.clone())) && inside(&reader.corners(&place), point)
    })?;
    Some(held_on(page, id, row, other.1.id, ("Width*0.5", "Height*0.5")))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/arms/tests.rs"]
pub(super) mod tests;
