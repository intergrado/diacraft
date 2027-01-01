//! Work tallies of stencils as shipped: nothing is counted.

/// Counts a binding pushed on the stack of a `Scope`.
pub(crate) fn binding_pushed() {}

/// Counts a sheet compared with a candidate style of the drawing.
pub(crate) fn sheet_compared() {}

/// Counts a sheet fingerprinted.
pub(crate) fn sheet_fingerprinted() {}

/// Counts a style sheet visited by a walk of the styles a sheet names.
pub(crate) fn style_visited() {}

/// Counts colour-table entries examined, `entries` in all.
pub(crate) fn colour_table_examined(_entries: usize) {}

/// Counts steps put on the stack of the walk of kept text, `steps` in all.
pub(crate) fn steps_pushed(_steps: usize) {}

/// Counts a reading of the drain parts of a page.
pub(crate) fn drain_parts_read() {}

/// Counts a cell that Inventory read of a shape to tell whether it is a drain part, and for one its part text.
pub(crate) fn inventory_cell_read() {}

/// Counts master names read to list the source's masters, `names` in all.
pub(crate) fn master_names_read(_names: usize) {}

/// Counts a master whose form after a save was worked out.
pub(crate) fn master_form_made() {}

/// Counts the names of the drawing's masters read, `masters` of them, to give a copied master a free name.
pub(crate) fn drawing_names_read(_masters: usize) {}

/// Counts a decode of the stencil index.
pub(crate) fn index_decoded() {}
