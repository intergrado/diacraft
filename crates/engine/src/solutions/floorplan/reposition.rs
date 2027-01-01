//! The drag of a Reposition Wall handle of an "L" or a "T" Room, as the writes of a law of the master's own (`docs/commands/stencils.md`): the wall inside the room's box that
//! the handle stands nearest to **in the master** moves with the handle, across itself, and what sits in the walls goes with it. A room's walls keep their share of its size and
//! its handles their distance from an edge, so in a room of another size a handle may stand nearer to another wall.
//!
//! **What is written**: the four corners of the wall on that axis, as shares of the room's `Width` or `Height` like the master's, in the room's own rows of the two lines, and the handle's
//! place. A wall stops where a wall beside it would be shorter than it is thick.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef};
use serde_json::{Value, json};

use super::Kind;
use super::kinds::kind_of_id;
use super::sides::{Side, sides_of};
use super::walls::{Band, NEAR, digits, inherited};
use crate::draw::Reader;

/// The behaviour of a handle that keeps its distance from the left or the lower edge: the axis such a handle moves its wall on.
const MOVES: f64 = 2.0;

/// The writes of a drag of the handle `row` of the room `id` on `page`, an instance of the built-in master `master`, by `delta` in the room's frame, as one `sheet.set_cells` request.
/// `None` for any other master, for a handle that moves no wall, and for a room whose figure is not a room's.
pub(crate) fn control_drag_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Value> {
    if kind_of_id(master) != Some(Kind::Room) {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at.clone()));
    let control = |cell: &str| reader.addr_number(&sheet, &CellAddr::in_row("Control", None, RowKey::name(row), cell));
    let across = match (control("XCon") == MOVES, control("YCon") == MOVES) {
        (true, false) => true,
        (false, true) => false,
        _ => return None,
    };
    let (of, axis, from) = if across { ("Width", "", control("X")) } else { ("Height", ".Y", control("Y")) };
    let figure = inherited(doc, &at);
    let n = wall_of(&reader, &ShapeRef::top(Owner::Master(doc.shape(&at)?.master?), 0), row, across, &figure)?;
    let sides = sides_of(&reader, id, &at, &figure);
    let side = sides.get(n)?.side.as_ref()?;
    let size = reader.number(&sheet, of);
    let by = held(&sides, n, across, if across { delta.0 } else { delta.1 })?;
    let write = |cell: String, formula: String| json!({"page": page, "id": id, "cell": cell, "formula": formula});
    let mut writes: Vec<Value> =
        side.across_corners().into_iter().map(|(cell, at)| write(cell, format!("{of}*{}", digits((at + by) / size)))).collect();
    writes.push(write(format!("Controls.{row}{axis}"), format!("{} IN", digits(from + by))));
    Some(json!({ "writes": writes }))
}

/// The number of the wall the handle `row` moves, by where both stand in the shape `at` of the room's master: of the walls that stand across the axis (upright with `across`), run past the
/// handle and lie inside the room's box, the nearest.
fn wall_of(reader: &Reader<'_>, at: &ShapeRef, row: &str, across: bool, figure: &BTreeSet<u32>) -> Option<usize> {
    let sheet = SheetRef::Shape(at.clone());
    let place = |cell: &str| reader.addr_number(&sheet, &CellAddr::in_row("Control", None, RowKey::name(row), cell));
    let (handle, size) = ((place("X"), place("Y")), reader.number(&sheet, if across { "Width" } else { "Height" }));
    sides_of(reader, 0, at, figure)
        .iter()
        .enumerate()
        .filter_map(|(n, band)| Some((n, band, band.side.as_ref()?)))
        .filter(|(_, band, side)| {
            let ([(low, high), _], (along, _)) = (side.stretches(), side.of_room(handle));
            let edge = side.outside_at();
            side.is_upright() == across && along >= low - band.slack() && along <= high + band.slack() && edge > NEAR && edge < size - NEAR
        })
        .min_by(|(_, a, one), (_, b, other)| {
            let off = |band: &Band, side: &Side| (side.of_room(handle).1 - band.thickness * 0.5).abs();
            off(a, one).total_cmp(&off(b, other))
        })
        .map(|(n, ..)| n)
}

/// How far the wall `n` of `sides` goes when it is asked to go `by`: until the wall before it or the one after it is as short as it is thick.
fn held(sides: &[Band], n: usize, across: bool, by: f64) -> Option<f64> {
    let count = sides.len();
    let (own, before, after) = (sides.get(n)?, sides.get((n + count - 1) % count)?, sides.get((n + 1) % count)?);
    let way = |band: &Band| band.side.as_ref().map(|side| if across { side.way().0 } else { side.way().1 });
    // The wall before it grows with a move along its own way, and the one after it shortens.
    let (before, after) = ((before.length, way(before)?), (after.length, -way(after)?));
    let mut by = by;
    for (length, grows) in [before, after] {
        let room = (length - own.thickness).max(0.0);
        by = if grows > 0.0 { by.max(-room) } else { by.min(room) };
    }
    by.is_finite().then_some(by)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/reposition/tests.rs"]
mod tests;
