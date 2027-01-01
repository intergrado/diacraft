//! Connectors: how they are added, glued, split, marked and reversed, and their connection points.

pub mod attached;
pub mod conn_marker;
pub mod conn_points;
pub mod conn_refs;

pub(super) mod autoconnect;
pub(super) mod beside;
pub(super) mod carried;
pub(crate) mod connector_glue;
pub(crate) mod connector_split;
pub(super) mod connectors;
pub(super) mod end_style;
pub(crate) mod flow_point;
pub(super) mod glue;
pub(super) mod inner_point;
pub(super) mod line_glue;
pub(super) mod odg_glue;
pub(crate) mod odg_stand;
pub(crate) mod of_master;
pub(crate) mod one_point;
pub(crate) mod path_label;
pub(crate) mod pin_glue;
pub(super) mod reverse;
pub(super) mod row_glue;
pub(super) mod slant_glue;
pub(crate) mod walkglue;
