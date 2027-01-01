//! What the tests of several files share.

pub mod opened;

pub(crate) mod activities;
pub(crate) mod facing;
pub(crate) mod gauge;
pub(crate) mod glue_target;
pub(crate) mod jump_rows;
pub(crate) mod lines_drawn;
pub(crate) mod native_common;
pub(crate) mod odg_build;
pub(crate) mod sheet_files_world;
pub(crate) mod sheet_rows;
pub(crate) mod simulation;
pub(crate) mod simulation_drawing;
pub(crate) mod stencil_box;
pub(crate) mod typing;
pub(crate) mod untimed;

/// The document part of a VSDX package.
pub(crate) const DOCUMENT_PART: &str = "visio/document.xml"; // brand-ok: a part name the format defines
/// The part of a VSDX package that holds its first page, as the package names it.
pub(crate) const PAGE_PART: &str = "/visio/pages/page1.xml"; // brand-ok: a part name the format defines
