//! The shapes of the drawing as its file was last read or saved, those of its pages and of its masters: what [`super::Compare::for_splice`] asks whether a save rewrote a shape or made it new.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Owner, Shape, ShapeList};

use super::super::meter::Meter;

/// Where each shape of `base` is held, and each shape by its owner and `ID`, a step each. A drawing past the steps has none, and every shape is then compared whole.
pub(super) fn of<'d>(base: &'d Document, meter: &Meter) -> (HashSet<usize>, HashMap<(Owner, u32), &'d Shape>) {
    let (mut held, mut known) = (HashSet::new(), HashMap::new());
    let pages = base.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes));
    let masters = base.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes));
    let mut lists: Vec<(Owner, &ShapeList)> = pages.chain(masters).collect();
    while let Some((owner, list)) = lists.pop() {
        if !meter.charge(list.len().saturating_add(1)) {
            return Default::default();
        }
        for shape in list.iter() {
            held.insert(std::ptr::from_ref::<Shape>(shape).addr());
            known.insert((owner, shape.id), &**shape);
            if !shape.children.is_empty() {
                lists.push((owner, &shape.children));
            }
        }
    }
    (held, known)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/held_shapes/tests.rs"]
mod tests;
