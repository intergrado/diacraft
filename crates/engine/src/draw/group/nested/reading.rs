//! A cell of a member whose formula, its own or its master's, reads the size of the group it is directly in, and that a person's edit wrote a number over, holds a
//! share of that size again. A part of a shape from a master so goes along when the whole is sized, as it did before the edit.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, ShapeRef, SheetRef};

use super::{Axis, SAME_NUMBER, TIED, Tie, is_tie_to, note_work, retie};
use crate::draw::read::Reader;
use crate::draw::{Problem, shape_mut, sheet_refs};

/// The cells of a member's place and size and of a line's ends, with the side of the group that each lies along.
const CELLS: [(&str, Axis); 8] = [
    ("PinX", Axis::X),
    ("PinY", Axis::Y),
    ("Width", Axis::X),
    ("Height", Axis::Y),
    ("BeginX", Axis::X),
    ("BeginY", Axis::Y),
    ("EndX", Axis::X),
    ("EndY", Axis::Y),
];

/// A member that an edit changed: its group (`ID`, and where it was before the edit) and where the member was and is now.
pub(in crate::draw) struct Part {
    pub(in crate::draw) group: u32,
    pub(in crate::draw) group_was: ShapeRef,
    pub(in crate::draw) was: ShapeRef,
    pub(in crate::draw) now: ShapeRef,
}

/// What [`share_again`] does to the cells of one member.
#[derive(Default)]
struct Writes {
    /// The cells whose number is the one they had: each is as it was, the cell the member held or none.
    kept: Vec<(CellAddr, Option<Cell>)>,
    /// The cells with another number, which are shares of the group's size.
    shares: Vec<Tie>,
}

/// Writes again what an edit of `part` wrote numbers over in the cells that, in `before`, read a size of its group: a cell whose number the edit left is as it was, and any other is a share
/// of the group's size `extent` (`Width`, `Height`). The cells for which `typed` answers were given numbers by name, and stand.
pub(in crate::draw) fn share_again(
    doc: &mut Document,
    before: &Document,
    part: &Part,
    extent: (f64, f64),
    typed: &dyn Fn(&str) -> bool,
) -> Result<(), Problem> {
    let Owner::Page(page) = part.now.owner else { return Ok(()) };
    let writes = plan(doc, before, part, typed);
    if !writes.kept.is_empty() {
        let shape = shape_mut(doc, page, &part.now.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        for (addr, cell) in writes.kept {
            match cell {
                Some(cell) => {
                    shape.counted_sheet().set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
                }
                None => {
                    Arc::make_mut(&mut shape.sheet).remove_cell(&addr);
                }
            }
        }
    }
    retie(doc, part.group, &writes.shares, extent)?;
    Ok(())
}

fn plan(doc: &Document, before: &Document, part: &Part, typed: &dyn Fn(&str) -> bool) -> Writes {
    let mut writes = Writes::default();
    let (Some(was), Some(now)) = (before.shape(&part.was), doc.shape(&part.now)) else { return writes };
    let (old_sheet, new_sheet) = (SheetRef::Shape(part.was.clone()), SheetRef::Shape(part.now.clone()));
    let (old, new) = (Reader::new(before), Reader::new(doc));
    for (name, lies) in CELLS {
        note_work(1);
        let key = CellName::new(name);
        // A number stands where the edit wrote one.
        if typed(name) || !now.sheet.cells.get(&key).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Absent)) {
            continue;
        }
        let held = was.sheet.cells.get(&key);
        // A tie the member held itself in a cell that [`super::ties_to`] lists is [`super::keep_ties`]'s and [`retie`]'s, which `tie_again` runs. An end of a line is no such cell.
        let own_tie = held.is_some_and(|cell| matches!(&cell.formula, FormulaSlot::Local(f) if is_tie_to(&f.source, part.group)));
        if own_tie && TIED.iter().any(|(tied, ..)| *tied == name) {
            continue;
        }
        let addr = CellAddr::direct(name);
        let Some(axis) = read_side(&old, &old_sheet, &addr, part, lies) else { continue };
        if (new.number(&new_sheet, name) - old.number(&old_sheet, name)).abs() <= SAME_NUMBER {
            writes.kept.push((addr, held.cloned()));
        } else {
            writes.shares.push(Tie { at: part.now.clone(), addr, axis });
        }
    }
    writes
}

/// The side of the group that the formula of the cell at `addr` reads, when it reads one: where it reads both, the side `lies` that the cell lies along. A formula found on the master names
/// the group by the master's `ID`s.
fn read_side(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr, part: &Part, lies: Axis) -> Option<Axis> {
    let found = reader.resolver().resolve(sheet, addr)?;
    // A cell under `GUARD` is not for an edit by hand to write, and is left as it is.
    let cell = found.formula.cell.filter(|cell| !cell.is_guarded())?;
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let names_group = |id: u32| match &found.rebind {
        Some(rebind) => reader.resolver().rebind(rebind, id).as_ref() == Some(&part.group_was),
        None => id == part.group,
    };
    let (mut wide, mut high) = (false, false);
    for (_, end, _) in sheet_refs(&formula.source).into_iter().filter(|(_, _, id)| names_group(*id)) {
        match formula.source.get(end..).and_then(side_after) {
            Some(Axis::X) => wide = true,
            Some(Axis::Y) => high = true,
            None => {}
        }
    }
    match (wide, high) {
        (false, false) => None,
        (true, false) => Some(Axis::X),
        (false, true) => Some(Axis::Y),
        (true, true) => Some(lies),
    }
}

/// The side that `rest`, the text after `Sheet.<id>`, reads: `!Width` or `!Height`.
fn side_after(rest: &str) -> Option<Axis> {
    let cell = rest.trim_start_matches('\'').trim_start().strip_prefix('!')?.trim_start();
    let end = cell.find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_')).unwrap_or(cell.len());
    match cell.get(..end)? {
        "Width" => Some(Axis::X),
        "Height" => Some(Axis::Y),
        _ => None,
    }
}
