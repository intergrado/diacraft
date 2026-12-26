//! The frame of a line that is written as the outline it draws, as the page has it.

use diacraft_doc::{Cell, CellName, Cells, Value};

use super::turn_cells_on_page;
use crate::read::Affine;
use crate::write::elements::own::{NO_TURN, PageTurn};

/// **The frame cells that DiaCraft's data carries for a line in a group, as the page shows them**, for a line that is written as the outline it draws: the values of its pin and of its two
/// ends by `outer`, the map of the groups round it, and those of its turn and its flips by `turn`. The outline is in the page's coordinates, and the reader holds it against what these cells draw before any group
/// measures the line. The formulas stay, and so does a cell that holds no number.
///
/// **A turn or a flip that only the groups give is carried too**, in a cell the line itself has not: it reads back as 0 in the group's frame, where "gone" would say the page's 0.
pub(crate) fn segment_on_page(cells: &mut Cells, (outer, turn): (&Affine, PageTurn)) {
    for (across, up) in [("PinX", "PinY"), ("BeginX", "BeginY"), ("EndX", "EndY")] {
        let number = |name: &str| cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).filter(|n| n.is_finite());
        let Some((x, y)) = number(across).zip(number(up)) else { continue };
        let (x, y) = outer.apply(x, y);
        for (name, value) in [(across, x), (up, y)] {
            if let (Some(cell), Some(value)) = (cells.get_mut(name), Value::from_number(value)) {
                cell.value = Some(value);
            }
        }
    }
    for (name, given) in [("Angle", turn.angle.abs() > NO_TURN), ("FlipX", turn.flips.0 == -1.0), ("FlipY", turn.flips.1 == -1.0)] {
        if given && !cells.contains_key(name) {
            cells.insert(CellName::new(name), Cell::constant(Value::from_text("0")));
        }
    }
    turn_cells_on_page(cells, turn);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/native/segment_on_page/tests.rs"]
mod tests;
