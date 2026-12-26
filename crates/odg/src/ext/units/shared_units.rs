//! The sections that units made of the sections that shapes hold between them, each held once for every shape that says the same.
//!
//! A read gives the shapes of one size their connection rows once. A unit put on a cell of such a section would give each shape a section of its own, though the shapes of a page nearly always say the
//! same units: so what the units made of a section is kept, and the next shape that says the same of it is given the same section.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellName, Row, Section};

use super::Unit;
use crate::error::OdgError;
use crate::read::{ITEMS_PER_CELL, Reader, cost};

/// The most sections that are kept: past them each shape is given its own, and charged for it.
const MOST_KEPT: usize = 4_096;

/// The items the place of a section kept here takes in its table, with the pointers to the two sections.
const PLACE: usize = 2;

/// The sections that units made (see the module documentation), by the section that shapes shared and what the units changed of it.
#[derive(Default)]
pub(crate) struct SharedUnits {
    made: HashMap<(*const Section, Vec<RowChange>), Made>,
}

/// A section that units made.
struct Made {
    /// The section it was made of: held, so that no other section is ever found by its address.
    _of: Arc<Section>,
    section: Arc<Section>,
}

/// A cell of a row whose unit a list changes: the row's index, the cell's name and the unit.
pub(super) type RowChange = (usize, CellName, Unit);

/// Puts `changes` on `section`. **What that copies of what other shapes hold too is charged before it is copied**, and what was made of the same section by the same changes before is taken as it is.
pub(super) fn put_shared(r: &mut Reader<'_>, section: &mut Arc<Section>, changes: Vec<RowChange>) -> Result<(), OdgError> {
    let is_shared = Arc::strong_count(section) > 1;
    let key = (Arc::as_ptr(section), changes);
    if is_shared && let Some(made) = r.ext.units.made.get(&key) {
        *section = Arc::clone(&made.section);
        return Ok(());
    }
    let copied = copies(section, &key.1);
    r.take_items(copied)?;
    if !is_shared || r.ext.units.made.len() >= MOST_KEPT {
        put(section, &key.1);
        return Ok(());
    }
    let kept = PLACE.saturating_add(key.1.len());
    r.take_items(kept)?;
    r.holds_for_later(copied.saturating_add(kept));
    let of = Arc::clone(section);
    put(section, &key.1);
    r.ext.units.made.insert(key, Made { _of: of, section: Arc::clone(section) });
    Ok(())
}

/// Puts `changes` on `section`, which is copied where others hold it too.
pub(super) fn put(section: &mut Arc<Section>, changes: &[RowChange]) {
    let rows = &mut Arc::make_mut(section).rows;
    for (at, name, unit) in changes {
        if let Some(cell) = rows.get_mut(*at).and_then(|row| Arc::make_mut(row).cells.get_mut(name.as_str())) {
            cell.unit.clone_from(unit);
        }
    }
}

/// The items of the row that a change of `row` makes: none where nothing else holds it.
pub(crate) fn copied_for_a_change(row: &Arc<Row>) -> usize {
    if Arc::strong_count(row) > 1 { cost::ROW.saturating_add(row.cells.len().saturating_mul(ITEMS_PER_CELL)) } else { 0 }
}

/// What `changes` of the rows of `section` copy of what other shapes hold too, at the reader's prices: the section with its own cells, and each row that is changed.
fn copies(section: &Arc<Section>, changes: &[RowChange]) -> usize {
    let is_shared = Arc::strong_count(section) > 1;
    let own = if is_shared {
        cost::SECTION.saturating_add(cost::SECTION_CELLS).saturating_add(section.cells.len().saturating_mul(ITEMS_PER_CELL))
    } else {
        0
    };
    let mut last = None;
    changes.iter().filter(|(at, ..)| last.replace(*at) != Some(*at)).filter_map(|(at, ..)| section.rows.get(*at)).fold(own, |sum, row| {
        // (A copy of the section holds each of its rows beside the section the others hold.)
        let copied = is_shared || Arc::strong_count(row) > 1;
        if copied { sum.saturating_add(cost::ROW).saturating_add(row.cells.len().saturating_mul(ITEMS_PER_CELL)) } else { sum }
    })
}
