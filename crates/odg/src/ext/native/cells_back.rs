//! Whether the cells of a shape are in the file made as the save promises them.

use diacraft_doc::{Cell, CellName, Cells, Value};

use super::gradient;
use crate::ext::member_positions;
use crate::ext::payload::Tier2;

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

/// Whether `read`, a cell of the shape the file made gives, holds the cell `name` that its data `t` carried: the same cell ([`cell_reads_back`]); a place measured from
/// the corner of a group, for a shape whose data says so (`Tier2::measured`); or a place of a member of a group (`member_positions::AXES`, with no formula) within `off`
/// inches of the one carried. `off` is what the save allowed the frames of the groups round the shape (`write::groups::tolerance`, a share for each) and 0 for a shape of
/// no group: a group whose frame is its members' box within that is written with no frame of its own, and a read measures its members from the corner of the box.
pub(crate) fn carried_reads_back(t: &Tier2, name: &CellName, carried: &Cell, read: &Cell, off: f64) -> bool {
    if cell_reads_back(carried, read) || t.measured.contains(name) && member_positions::measured_alike(carried, read) {
        return true;
    }
    let number = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
    off > 0.0
        && member_positions::AXES.contains(&name.as_str())
        && (carried.formula.text(), read.formula.text()) == (None, None)
        && (&carried.error, &carried.extra, &carried.raw) == (&read.error, &read.extra, &read.raw)
        && number(carried).zip(number(read)).is_some_and(|(was, is)| (was - is).abs() <= off)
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
