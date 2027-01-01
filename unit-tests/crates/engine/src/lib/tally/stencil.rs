//! Work tallies of stencils for tests: bindings pushed on a scope, sheets compared and fingerprinted, colour-table entries examined, steps put on the stack of the walk of kept text, and
//! readings of the drain parts of a page.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Decodes of the stencil index in this process, on whatever thread: a new session is held to none.
static INDEX_DECODES: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Bindings pushed on a `Scope`'s stack, for the test that holds a copy to one pass over its declarations.
    static BINDINGS_PUSHED: Cell<usize> = const { Cell::new(0) };
    /// Sheets compared with a candidate style of the drawing.
    static SHEET_COMPARES: Cell<usize> = const { Cell::new(0) };
    /// Sheets fingerprinted for the grouping of styles by name and print.
    static SHEETS_FINGERPRINTED: Cell<usize> = const { Cell::new(0) };
    /// Style sheets visited by walks of the styles a sheet names.
    static STYLES_VISITED: Cell<usize> = const { Cell::new(0) };
    /// Colour-table entries examined by the planning of the copy.
    static COLOUR_ENTRIES_EXAMINED: Cell<usize> = const { Cell::new(0) };
    /// Steps put on the stack of the walk of kept text.
    static STEPS_PUSHED: Cell<usize> = const { Cell::new(0) };
    /// Readings of the drain parts of a page.
    static DRAIN_PARTS_READ: Cell<usize> = const { Cell::new(0) };
    /// Master names read to list the source's masters.
    static MASTER_NAMES_READ: Cell<usize> = const { Cell::new(0) };
    /// Masters of the drawing whose names were read to give a copied master a free name.
    static DRAWING_NAMES_READ: Cell<usize> = const { Cell::new(0) };
    /// Masters whose form after a save was worked out.
    static MASTER_FORMS_MADE: Cell<usize> = const { Cell::new(0) };
}

thread_local! {
    static INVENTORY_CELLS: Cell<usize> = const { Cell::new(0) };
}

/// Sets every count back to zero.
pub(crate) fn reset() {
    BINDINGS_PUSHED.with(|c| c.set(0));
    SHEET_COMPARES.with(|c| c.set(0));
    SHEETS_FINGERPRINTED.with(|c| c.set(0));
    STYLES_VISITED.with(|c| c.set(0));
    COLOUR_ENTRIES_EXAMINED.with(|c| c.set(0));
    STEPS_PUSHED.with(|c| c.set(0));
    DRAIN_PARTS_READ.with(|c| c.set(0));
    MASTER_NAMES_READ.with(|c| c.set(0));
    DRAWING_NAMES_READ.with(|c| c.set(0));
    MASTER_FORMS_MADE.with(|c| c.set(0));
}

/// Counts a binding pushed on the stack of a `Scope`.
pub(crate) fn binding_pushed() {
    BINDINGS_PUSHED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The bindings pushed on the stack of a `Scope`.
pub(crate) fn bindings_pushed() -> usize {
    BINDINGS_PUSHED.with(Cell::get)
}

/// Counts a sheet compared with a candidate style of the drawing.
pub(crate) fn sheet_compared() {
    SHEET_COMPARES.with(|c| c.set(c.get().saturating_add(1)));
}

/// The sheets compared with a candidate style of the drawing.
pub(crate) fn sheet_compares() -> usize {
    SHEET_COMPARES.with(Cell::get)
}

/// Counts a sheet fingerprinted.
pub(crate) fn sheet_fingerprinted() {
    SHEETS_FINGERPRINTED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The sheets fingerprinted.
pub(crate) fn sheets_fingerprinted() -> usize {
    SHEETS_FINGERPRINTED.with(Cell::get)
}

/// Counts a style sheet visited by a walk of the styles a sheet names.
pub(crate) fn style_visited() {
    STYLES_VISITED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The style sheets visited since the last reset.
pub(crate) fn styles_visited() -> usize {
    STYLES_VISITED.with(Cell::get)
}

/// Counts colour-table entries examined, `entries` in all.
pub(crate) fn colour_table_examined(entries: usize) {
    COLOUR_ENTRIES_EXAMINED.with(|c| c.set(c.get().saturating_add(entries)));
}

/// The colour-table entries examined.
pub(crate) fn colour_entries_examined() -> usize {
    COLOUR_ENTRIES_EXAMINED.with(Cell::get)
}

/// Counts steps put on the stack of the walk of kept text, `steps` in all.
pub(crate) fn steps_pushed(steps: usize) {
    STEPS_PUSHED.with(|c| c.set(c.get().saturating_add(steps)));
}

/// The steps put on the stack of the walk of kept text.
pub(crate) fn steps_pushed_count() -> usize {
    STEPS_PUSHED.with(Cell::get)
}

/// Counts a reading of the drain parts of a page.
pub(crate) fn drain_parts_read() {
    DRAIN_PARTS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The readings of the drain parts of a page.
pub(crate) fn drain_parts_readings() -> usize {
    DRAIN_PARTS_READ.with(Cell::get)
}

/// Counts a cell that Inventory read of a shape to tell whether it is a drain part, and for one its part text.
pub(crate) fn inventory_cell_read() {
    INVENTORY_CELLS.with(|count| count.set(count.get() + 1));
}

/// The cells Inventory read since the last call.
pub(crate) fn inventory_cells_read() -> usize {
    INVENTORY_CELLS.with(|count| count.replace(0))
}

/// Counts master names read to list the source's masters, `names` in all.
pub(crate) fn master_names_read(names: usize) {
    MASTER_NAMES_READ.with(|c| c.set(c.get().saturating_add(names)));
}

/// The master names read since the last reset.
pub(crate) fn master_names_read_count() -> usize {
    MASTER_NAMES_READ.with(Cell::get)
}

/// Counts a master whose form after a save was worked out.
pub(crate) fn master_form_made() {
    MASTER_FORMS_MADE.with(|c| c.set(c.get().saturating_add(1)));
}

/// The masters whose form after a save was worked out since the last reset.
pub(crate) fn master_forms_made() -> usize {
    MASTER_FORMS_MADE.with(Cell::get)
}

/// Counts the names of the drawing's masters read, `masters` of them, to give a copied master a free name.
pub(crate) fn drawing_names_read(masters: usize) {
    DRAWING_NAMES_READ.with(|c| c.set(c.get().saturating_add(masters)));
}

/// The masters whose names were read since the last reset.
pub(crate) fn drawing_names_read_count() -> usize {
    DRAWING_NAMES_READ.with(Cell::get)
}

/// Counts a decode of the stencil index.
pub(crate) fn index_decoded() {
    INDEX_DECODES.fetch_add(1, Ordering::Relaxed);
}

/// The decodes of the stencil index in this process.
pub(crate) fn index_decodes() -> usize {
    INDEX_DECODES.load(Ordering::Relaxed)
}
