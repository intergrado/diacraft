//! Whether the cells of a shape are in the file made as the save promises them.

use diacraft_doc::{Cell, CellName, Cells};

use super::gradient;

/// Whether two cells are the same for what a save promises: the same formula text, and where there is none the same value (the same text, or the same
/// number within a rounding), the same error, attributes and content; the unit is not compared: the read-back does not judge units.
pub(super) fn cell_reads_back(a: &Cell, b: &Cell) -> bool {
    if a.formula.text() != b.formula.text() || a.error != b.error || a.extra != b.extra || a.raw != b.raw {
        return false;
    }
    if a.formula.text().is_some() {
        return true;
    }
    match (&a.value, &b.value) {
        (Some(x), Some(y)) => {
            x.text() == y.text() || x.number().zip(y.number()).is_some_and(|(m, n)| (m - n).abs() <= 1e-9 * (1.0 + m.abs().max(n.abs())))
        }
        (None, None) => true,
        _ => false,
    }
}

/// Whether the cells `a` are the cells `b` ([`cell_reads_back`]), each name a step.
pub(super) fn cells_read_back(a: &Cells, b: &Cells, steps: &mut u64) -> bool {
    let names: std::collections::BTreeSet<&CellName> = a.keys().chain(b.keys()).collect();
    names.into_iter().all(|name| {
        *steps = steps.saturating_add(1);
        match (a.get(name), b.get(name)) {
            (Some(x), Some(y)) => cell_reads_back(x, y),
            (x, y) => gradient::default_zero(name.as_str(), x.or(y), false),
        }
    })
}
