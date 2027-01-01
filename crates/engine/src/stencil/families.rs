//! The families of the built-in stencils: the generated tables and the families drawn in code.

pub(crate) mod drawn;
pub(super) mod tables;

use super::MasterSpec;
#[cfg(feature = "stencil-tables")]
use super::master_parts::solid;
#[cfg(feature = "stencil-tables")]
use super::{
    family_engineering_process, family_extras, family_flowchart, family_infographics, family_maps_site, family_network, family_plumbing,
    family_schedule,
};

/// [`super::drops_filled`] as the tables answer it: what the generator writes into the index. No master of the basic set is one.
#[cfg(feature = "stencil-tables")]
pub(super) fn tables_drop_filled(spec: &MasterSpec) -> bool {
    family_extras::drops_filled(spec)
        || family_network::drops_filled(spec)
        || family_maps_site::drops_filled(spec)
        || family_infographics::drops_filled(spec)
        || family_plumbing::drops_filled(spec)
        || family_schedule::drops_filled(spec)
        || family_engineering_process::drops_filled(spec)
        || family_flowchart::arrow_menus::drops_filled(spec)
        || solid::drops_filled(spec)
}

#[cfg(not(feature = "stencil-tables"))]
pub(super) fn tables_drop_filled(_: &MasterSpec) -> bool {
    false
}
