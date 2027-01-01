//! The formulas of a shape whose values its own style leaves to the style above.

use diacraft_doc::{Cell, CellName};

use super::Pair;
use crate::ext::fingerprint::{CELLS, GRID_CELLS, cell_fp};
use crate::write::elements::own::{self, Said, Tier2Delta};
use crate::write::styling::gradient::SWITCH;
use crate::write::styling::stylemap::{CellVal, StyleEdit};

/// **A formula whose value the style above the shape says is written when the shape gets another style.** Another program may leave out an attribute that the style above says as well, and the shape shows what it did.
/// Another style in its place says another value, or none, which the file would show beside the formula.
pub(super) fn say(pair: &Pair<'_>, edit: &mut StyleEdit, delta: &mut Option<Tier2Delta>) {
    let Some(natives) = pair.natives.as_ref().filter(|_| edit.parent.is_some()) else { return };
    for name in CELLS.into_iter().chain(GRID_CELLS.map(|(name, _)| name)) {
        let Some(said) = natives.cells.get(name).filter(|said| said.is_from_above()) else { continue };
        let Some(cell) = pair.doc.shape.sheet.cells.get(name) else { continue };
        let Some(written) = CellVal::cached(cell) else { continue };
        let is_shown = said.is_shown(cell_fp(name, cell.value.clone().map(Cell::constant).as_ref()));
        if !is_shown || edit.changes.iter().any(|(changed, _)| *changed == name) {
            continue;
        }
        let delta = delta.get_or_insert_default();
        // The switch of a gradient has no attribute without the gradient, whose stops are those of the style that the shape leaves.
        if name == SWITCH {
            delta.restated.push((name, Said::Unjudged));
        } else {
            edit.changes.push((name, Some(written)));
            delta.formulas_written.push(CellName::new(name));
        }
    }
    // The four margins are written together.
    if let Some(delta) = delta.as_mut().filter(|_| edit.margins.is_empty()) {
        own::sheet_compare::margins(&pair.doc.shape.sheet, edit, delta);
    }
}
