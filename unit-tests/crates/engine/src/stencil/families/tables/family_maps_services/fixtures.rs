use super::extra_of;
use crate::stencil::MasterSpec;

/// The size rows of the master `spec` that follow its height, when the facts say it is a duct that joins: what `hooks::duct_join`'s own table must hold.
pub(in crate::stencil) fn joining_ties(spec: &MasterSpec) -> Option<Vec<&'static str>> {
    let duct = extra_of(spec)?.duct.filter(|duct| duct.joins)?;
    Some(duct.ties.iter().filter(|(_, cell)| *cell == "Height").map(|(row, _)| *row).collect())
}

/// Whether `id` is a master of this family.
pub(in crate::stencil) fn owns(id: &str) -> bool {
    super::tables::NAMES.iter().any(|(own, _)| *own == id)
}

/// Whether `id` is one of the doors and bays of Warehouse - Shipping and Receiving that have no height, as their specs give them: a gap in a wall band.
pub(in crate::stencil) fn no_height(id: &str) -> bool {
    super::finish::NO_HEIGHT.contains(&id)
}
