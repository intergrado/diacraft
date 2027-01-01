//! Builders and the registered stencils for the tests of the stencil module.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Master, RowKey, Shape, Value};

use super::model::us_sizes;
use super::{MasterSpec, StencilSpec, Units, build_master_in, stencil_spec};

/// Every registered stencil, shipped or not, in catalogue order: for the catalogue's own tests, which hold the registration to its rules before a family fills it.
pub(crate) fn registered() -> &'static [StencilSpec] {
    &stencil_spec::ALL_STENCILS
}

/// The master `spec` describes, as it is written into a US drawing under `id`: what the catalogue's tests read.
pub(in crate::stencil) fn build_master(spec: &MasterSpec, id: u32) -> Master {
    build_master_in(spec, id, Units::Us)
}

/// The page whose build of `spec` the pins hold. A master that got a US size after its metric one keeps the build it had for the metric page.
pub(in crate::stencil) fn pinned_units(spec: &MasterSpec) -> Units {
    if spec.keeps_metric_identity() { Units::Metric } else { Units::Us }
}

/// Whether `size` is the one that was read for `spec` on a US page.
pub(in crate::stencil) fn read_us(spec: &MasterSpec, size: (f64, f64)) -> bool {
    us_sizes::box_of(spec.id, spec.height).is_some_and(|read| (read.0 - size.0).abs() < 1e-12 && (read.1 - size.1).abs() < 1e-12)
}

/// Takes out of the master's shapes the tips that say what a control handle does (`family_general/tips.rs`): they draw nothing, and the pins of the first masters were made without them. A family's own
/// sentence, which the pins hold, stays. → the master.
pub(in crate::stencil) fn take_tips(master: &mut Master) -> &mut Master {
    if let Some(shape) = master.shapes.get_mut(0) {
        take_tips_of(Arc::make_mut(shape));
    }
    master
}

/// [`take_tips`] of `shape` and of its members.
fn take_tips_of(shape: &mut Shape) {
    let added: Vec<CellAddr> = shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Control")
        .flat_map(|section| section.rows.iter())
        .filter(|row| {
            let words = row.cells.get("Prompt").and_then(|cell| cell.value.as_ref()).map(Value::text);
            words.is_some_and(|words| !["Changes ", "Moves ", "Raises ", "Resizes ", "Sets ", "Slides "].iter().any(|verb| words.starts_with(verb)))
        })
        .filter_map(|row| row.name.as_deref().map(|name| CellAddr::in_row("Control", None, RowKey::name(name), "Prompt")))
        .collect();
    let sheet = Arc::make_mut(&mut shape.sheet);
    for addr in &added {
        sheet.remove_cell(addr);
    }
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            take_tips_of(Arc::make_mut(member));
        }
    }
}
