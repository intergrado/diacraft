//! The values of a shape of the file that a reader takes from the style above it, where the shape would show others.

use diacraft_doc::{CellName, SheetRef};

use super::Pair;
use crate::ext::fingerprint::{is_fingerprinted_cell, is_shadow_cell};
use crate::write::WriteWork;
use crate::write::elements::own::{self, Tier2Delta};
use crate::write::styling::held;
use crate::write::styling::left_out::{LeftOut, LineAbove, STOPS};
use crate::write::styling::stylemap::StyleEdit;

/// Whether the edit puts a style above the shape that names a cap, over the flat one that a read gave the shape since its file named none (4).
pub(super) fn has_another_cap_above(pair: &Pair<'_>, edit: &StyleEdit, work: &mut WriteWork) -> bool {
    let d = pair.doc.shape;
    if edit.parent.is_none() || !held::has_the_cap_of_a_read(d) {
        return false;
    }
    let at = pair.places.at(pair.page, d.id).map(SheetRef::Shape);
    at.is_some_and(|at| LeftOut::has_a_cap_above((pair.resolver, &at), &d.sheet, &mut work.cells_compared))
}

/// What the styles above the shape say of its cap and its corners, for an edit that may have the style of the shape name a cap: one of the pattern, or [`StyleEdit::flat_cap`].
pub(super) fn line_above(pair: &Pair<'_>, edit: &StyleEdit, work: &mut WriteWork) -> LineAbove {
    let d = pair.doc.shape;
    if !edit.flat_cap && !edit.changes.iter().any(|(cell, _)| *cell == "LinePattern") {
        return LineAbove::default();
    }
    let Some(at) = pair.places.at(pair.page, d.id).map(SheetRef::Shape) else { return LineAbove::default() };
    work.left_out.line_above((pair.resolver, &at), &d.sheet, &work.file_styles, &mut work.cells_compared)
}

/// Has DiaCraft's data hold the cells of the look that the shape has of its own and that a reader leaves out of the style that the save edits ([`LeftOut`](crate::write::styling::left_out::LeftOut)):
/// the shape got another style above it, or a value that a style of the file says as well.
pub(super) fn carry(pair: &Pair<'_>, edit: &StyleEdit, delta: &mut Option<Tier2Delta>, work: &mut WriteWork) {
    let d = pair.doc.shape;
    let Some(at) = pair.places.at(pair.page, d.id).map(SheetRef::Shape).filter(|_| !own::is_drawn_group(d)) else { return };
    let look = work.style_looks.get(&(pair.page.id, d.id));
    if work.left_out.stops((pair.resolver, &at), &d.sheet, &mut work.cells_compared) {
        let held = &mut delta.get_or_insert_default().sections;
        if !held.iter().any(|section| section.name.as_str() == STOPS) {
            held.extend(d.sheet.sections.iter().filter(|section| section.name.as_str() == STOPS).cloned());
        }
    }
    for name in work.left_out.cells((pair.resolver, &at), (&d.sheet, look), &mut work.cells_compared) {
        let key = CellName::new(name);
        let delta = delta.get_or_insert_default();
        // (The cells of a shadow are said again together, against the shadow that the style says.)
        if is_shadow_cell(name) && !pair.is_group() {
            delta.shadow_left_out.push(name);
            continue;
        }
        own::carry(delta, &key, d.sheet.cells.get(&key));
        let is_written = edit.changes.iter().any(|(changed, _)| *changed == name) || name.ends_with("Margin") && !edit.margins.is_empty();
        if is_written {
            delta.formulas_written.push(key);
        } else if !is_shadow_cell(name) && is_fingerprinted_cell(name) {
            delta.left_as_said.push(name);
        }
    }
}
