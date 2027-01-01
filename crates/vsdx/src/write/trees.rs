//! A part as a tree and how a save edits it: the package's trees with their relationships and content types, elements built from the model, the patch at the edited nodes.

pub(super) mod build;
pub(super) mod content_part;
pub(super) mod date_formulas;
mod dropped_records;
pub(super) mod par;
mod part_out;
pub(super) mod part_row;
pub(super) mod part_walk;
pub(super) mod parts;
pub(super) mod patch;
pub(super) mod picture_change;
pub(super) mod silent_rows;
mod splice;
pub(super) mod types;
