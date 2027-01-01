//! What a member holds of its group, made from a master or drawn: its `Width` and `PinX` are `Sheet.<group>!Width*<factor>` and its
//! `Height` and `PinY` `Sheet.<group>!Height*<factor>`, so the members follow the group when it is resized. The rule and the sample counts are in
//! `docs/commands/shapes.md`, "The size and place of a member" (the form is).
//!
//! The factor is the member's number over the group's, so the cell keeps the number it held, its cached value and its unit (`IN` when it had none).
//! A member set to Reposition only keeps its size: no size tie is written to it, and the choice writes numbers over the two it holds.
//! Where no form is given the value is kept, as the docs list: a line among them, whose size and pin are formulas of its ends,
//! and a guide, which has no size. No `Geometry` section, `LocPinX` or `LocPinY` is written here: the project rule adds an inherited
//! cell only after an evaluation changes its result, which `calc` does when a member is resized.
//! A member may also tie a cell of a `Geometry` row to its group (a file's, not written here): it is written again like the four cells, when the group is
//! refitted and when an edit of the member's points wrote over it ([`keep_ties`]). A cell that reads the group's size by another formula, the member's own or its master's, is a share again after
//! an edit wrote a number over it ([`share_again`]).

mod axis;
mod reading;

use std::f64::consts::PI;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, RowKey, Shape, ShapeRef, ShapeType, SheetRef, Value,
    WriteOrigin, WriteOutcome,
};

use crate::draw::Problem;
use crate::draw::arrange::same_angle;
use crate::draw::behavior_tab::Resize;
use crate::draw::read::Reader;

pub(in crate::draw) use reading::{Part, share_again};

use axis::Axis;

/// The four cells R50 counts, with the axis each follows and whether it is a size (a size lies along the shape's own axes, so a turned shape's is not tied).
const TIED: [(&str, Axis, bool); 4] = [("Width", Axis::X, true), ("Height", Axis::Y, true), ("PinX", Axis::X, false), ("PinY", Axis::Y, false)];

/// A group no longer than this (inches) along an axis has no factor to a cell: dividing by it gives a number that is noise.
const MIN_EXTENT: f64 = 1.0e-9;

/// Two numbers of a tied cell no further apart than this are the same one: a cell holds nine places.
const SAME_NUMBER: f64 = 1.0e-9;

/// The largest factor written, and the smallest but zero: a cell that is further from its group's size than this is kept as a value, so that the text of a
/// formula is short whatever a hostile file's numbers are.
const MAX_FACTOR: f64 = 1.0e6;
const MIN_FACTOR: f64 = 1.0e-9;

/// A cell of a member that is a tie to its group (`Sheet.<group>!Width*<factor>`): where it is and which of the group's cells it follows.
#[derive(Clone, Debug)]
pub(crate) struct Tie {
    at: ShapeRef,
    addr: CellAddr,
    axis: Axis,
}

/// A group as the members tied to it read it: its `ID`, its `Width` and `Height`, and the group the members came from, when they were in one.
struct Holder {
    id: u32,
    extent: (f64, f64),
    left: Option<u32>,
}

impl Tie {
    /// The tie that the cell `name` of the shape at `at` is, when it is one of the four that a group's size is read by.
    pub(crate) fn of(at: ShapeRef, name: &str) -> Option<Tie> {
        let (_, axis, _) = TIED.iter().find(|(tied, _, _)| *tied == name)?;
        Some(Tie { at, addr: CellAddr::direct(name), axis: *axis })
    }

    /// Whether the tie is a cell of a row, such as one of the shape's own geometry.
    pub(crate) fn is_in_a_row(&self) -> bool {
        self.addr.section.is_some()
    }

    /// Whether the tie is the cell `name` directly under its shape.
    pub(in crate::draw) fn is_cell(&self, name: &str) -> bool {
        self.addr.section.is_none() && self.addr.cell.as_str() == name
    }

    /// The same tie on the shape at `at` in `doc`, when a plain number stands in its cell there: `None` where the cell is gone or holds a formula, the tie itself among them.
    pub(in crate::draw) fn replaced_by_a_number(&self, doc: &Document, at: &ShapeRef) -> Option<Tie> {
        let cell = held_by(doc.shape(at)?, &self.addr)?;
        matches!(cell.formula, FormulaSlot::Absent).then(|| Tie { at: at.clone(), addr: self.addr.clone(), axis: self.axis })
    }

    /// The tie where its cell is after the rows of the `Geometry` section `section` took the numbers `renumbered`, each with its old and new `IX`.
    pub(in crate::draw) fn renumbered(&self, section: u32, renumbered: &[(u32, u32)]) -> Tie {
        let mut tie = self.clone();
        if tie.addr.section.as_ref().is_some_and(|key| key.ix == Some(section))
            && let Some(RowKey::Ix(row)) = tie.addr.row
            && let Some((_, now)) = renumbered.iter().find(|(old, _)| *old == row)
        {
            tie.addr.row = Some(RowKey::Ix(*now));
        }
        tie
    }
}

/// The cell at `addr` that the shape holds itself: directly under its sheet, or in a row of a section of its own. `None` for one it inherits and one of a deleted row.
fn held_by<'a>(shape: &'a Shape, addr: &CellAddr) -> Option<&'a Cell> {
    let Some(key) = &addr.section else { return shape.sheet.cells.get(&addr.cell) };
    let Some(RowKey::Ix(ix)) = addr.row else { return None };
    let section = shape.sheet.sections.iter().find(|s| !s.del && s.name == key.name && s.ix == key.ix)?;
    section.rows.iter().find(|r| !r.del && r.ix == Some(ix))?.cells.get(&addr.cell)
}

fn note_work(n: usize) {
    crate::tally::draw::tie_step(n);
}

/// The text of the factor that takes `extent` to `value`, when there is one: the shortest decimal that gives the same number back (the text of an `f64`
/// is never written with an exponent), `0` for nothing. `None` for a group with no extent, a number that is not finite, or a factor outside the range.
fn factor_text(value: f64, extent: f64) -> Option<String> {
    if !value.is_finite() || !extent.is_finite() || extent.abs() < MIN_EXTENT {
        return None;
    }
    let factor = value / extent;
    if factor == 0.0 {
        return Some("0".to_owned());
    }
    (factor.is_finite() && (MIN_FACTOR..=MAX_FACTOR).contains(&factor.abs())).then(|| format!("{factor}"))
}

/// Whether `source` is a tie to shape `parent` in the form this module writes and R30 gives: `Sheet.<parent>!Width` or `Sheet.<parent>!Height` times a number.
pub(crate) fn is_tie_to(source: &str, parent: u32) -> bool {
    tied_axis(source, parent).is_some()
}

/// The cell of shape `parent` that `source` ties to, when it is a tie.
fn tied_axis(source: &str, parent: u32) -> Option<Axis> {
    [Axis::X, Axis::Y].into_iter().find(|axis| is_tie_along(source, parent, *axis))
}

/// Whether `source` is a tie to the `axis` cell of shape `parent`: `Sheet.<parent>!Width` (x) or `Sheet.<parent>!Height` (y) times a number.
fn is_tie_along(source: &str, parent: u32, axis: Axis) -> bool {
    source.trim().strip_prefix(&format!("Sheet.{parent}!{}*", axis.cell())).is_some_and(|rest| rest.trim().parse::<f64>().is_ok())
}

/// The cell as a member of a group is to hold it, or `None` when it is to be kept as it is. `local` is the cell the member holds, `found` the cell by
/// inheritance (its value and unit when the member holds none). `parent` is the group the member came from, when it was in one.
fn tied_cell(local: Option<&Cell>, found: Option<&Cell>, group: u32, axis: Axis, extent: f64, parent: Option<u32>) -> Option<Cell> {
    // A formula the shape holds is data the file holds, unless it is a tie to the group the member has left: it is of the form written here, and the
    // member now follows its new group (it would otherwise follow one it is no longer in).
    if let Some(FormulaSlot::Local(f)) = local.map(|cell| &cell.formula)
        && !parent.is_some_and(|p| is_tie_to(&f.source, p))
    {
        return None;
    }
    let value: Value = local.and_then(|cell| cell.value.clone()).or_else(|| found.and_then(|cell| cell.value.clone()))?;
    let unit = local.and_then(|cell| cell.unit.clone()).or_else(|| found.and_then(|cell| cell.unit.clone())).unwrap_or_else(|| Arc::from("IN"));
    let factor = factor_text(value.number()?, extent)?;
    let mut cell = Cell::with_formula(&format!("Sheet.{group}!{}*{factor}", axis.cell()), Some(value));
    // The formula must have been read: a text the parser refuses is not written.
    if !matches!(&cell.formula, FormulaSlot::Local(f) if f.ast.is_ok()) {
        return None;
    }
    cell.unit = Some(unit);
    // What else the cell held (attributes the model has no field for) stays.
    if let Some(local) = local {
        cell.raw = local.raw.clone();
        cell.extra = local.extra.clone();
    }
    Some(cell)
}

/// Writes `Width`, `Height`, `PinX` and `PinY` of each of `members` (the shapes in the group `group_id`, at `group`, which came from the group
/// `parent` when they were in one) as formulas of the group, whether the member is made from a master or drawn. → how many cells
/// were written. A guarded cell is kept as it is, and so is any cell no form is given for (`docs/commands/shapes.md`, "The size and place of a member",
/// lists them). The cost is a fixed number of lookups for each member.
///
/// **No cell written here is worked out again**: each keeps the number it held, which is what its formula gives, so nothing that reads it has a new
/// result, and a recalculation of the readers would only meet whatever the file's cached results differ from this evaluator's by (`calc`'s).
pub(crate) fn tie_to_group(doc: &mut Document, group_id: u32, group: &ShapeRef, members: &[ShapeRef], parent: Option<u32>) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        let holder = Holder { id: group_id, extent: extent_of(&reader, group), left: parent };
        for at in members {
            plan_member(&reader, at, &holder, &mut writes);
        }
    }
    write_cells(doc, writes)
}

/// [`tie_to_group`] for every member directly in the group `group_id` on `page`. -> how many cells were written.
pub(crate) fn tie_members_of(doc: &mut Document, page: u32, group_id: u32) -> Result<usize, Problem> {
    let at = crate::draw::require_shape(doc, page, group_id)?;
    let members: Vec<ShapeRef> = {
        let Some(group) = doc.shape(&at) else { return Ok(0) };
        (0_u32..).zip(group.children.iter()).map(|(place, _)| at.child(place)).collect()
    };
    tie_to_group(doc, group_id, &at, &members, None)
}

/// [`tie_to_group`] for the members of the group at `at` and of every group inside it, each tied to the group it is directly in: what Convert to Group makes of
/// a picture in one step. No deeper than the model allows. → how many cells were written.
pub(in crate::draw) fn tie_all_below(doc: &mut Document, at: &ShapeRef) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        let mut stack = vec![at.clone()];
        while let Some(group) = stack.pop() {
            let Some(shape) = doc.shape(&group) else { continue };
            let holder = Holder { id: shape.id, extent: extent_of(&reader, &group), left: None };
            for (place, member) in (0_u32..).zip(shape.children.iter()) {
                let at = group.child(place);
                plan_member(&reader, &at, &holder, &mut writes);
                if !member.children.is_empty() && at.path.len() < MAX_SHAPE_DEPTH {
                    stack.push(at);
                }
            }
        }
    }
    write_cells(doc, writes)
}

/// The `Width` and the `Height` of the group at `group`.
fn extent_of(reader: &Reader<'_>, group: &ShapeRef) -> (f64, f64) {
    let sheet = SheetRef::Shape(group.clone());
    (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))
}

/// Plans in `writes` the ties of the member at `at` to its group `holder`: none for a line, whose size and pin are formulas of its ends, for a guide, which has no
/// size, and for a deleted-member marker.
fn plan_member(reader: &Reader<'_>, at: &ShapeRef, holder: &Holder, writes: &mut Vec<(SheetRef, CellWrite)>) {
    note_work(1);
    let Some(shape) = reader.doc().shape(at).filter(|shape| !shape.del && shape.kind != ShapeType::Guide) else { return };
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_one_d(&sheet) {
        return;
    }
    let angle = reader.number(&sheet, "Angle");
    let aligned = same_angle(angle, 0.0) || same_angle(angle, PI);
    let keeps_size = Resize::from_number(reader.number(&sheet, "ResizeMode")) == Resize::Reposition;
    for (name, axis, is_size) in TIED {
        note_work(1);
        if is_size && !aligned {
            continue;
        }
        let extent = if axis == Axis::X { holder.extent.0 } else { holder.extent.1 };
        let addr = CellAddr::direct(name);
        let found = reader.resolver().resolve(&sheet, &addr);
        let found = found.as_ref().and_then(|f| f.value.cell);
        let local = shape.sheet.cells.get(&CellName::new(name));
        let cell = if is_size && keeps_size {
            // No size tie, and one the member holds to the group it has left becomes the number it holds.
            let left_behind =
                matches!(local.map(|cell| &cell.formula), Some(FormulaSlot::Local(f)) if holder.left.is_some_and(|p| is_tie_to(&f.source, p)));
            if left_behind { held_cell(local, found) } else { None }
        } else {
            tied_cell(local, found, holder.id, axis, extent, holder.left)
        };
        let Some(cell) = cell else { continue };
        writes.push((sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
    }
}

/// Writes the cells in one batch. → how many were written: a cell the write kept (a guard) is not one.
fn write_cells(doc: &mut Document, writes: Vec<(SheetRef, CellWrite)>) -> Result<usize, Problem> {
    if writes.is_empty() {
        return Ok(0);
    }
    let outcomes = doc.write_batch(writes)?;
    Ok(outcomes.into_iter().filter(|outcome| *outcome == WriteOutcome::Written).count())
}

/// Makes each size and pin cell of `members`, shapes that are leaving the group `group_id`, whose own formula is a tie to that group's size the number it holds:
/// the shape would go on following a group it is not in (Remove from Group). Any other formula is kept, as in [`tie_to_group`]. → how many cells were written.
pub(in crate::draw) fn untie(doc: &mut Document, group_id: u32, members: &[ShapeRef]) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for at in members {
            note_work(1);
            let Some(shape) = doc.shape(at) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            for name in ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"] {
                note_work(1);
                let local = shape.sheet.cells.get(&CellName::new(name));
                if !matches!(local.map(|cell| &cell.formula), Some(FormulaSlot::Local(f)) if is_tie_to(&f.source, group_id)) {
                    continue;
                }
                let addr = CellAddr::direct(name);
                let found = reader.resolver().resolve(&sheet, &addr);
                let Some(cell) = held_cell(local, found.as_ref().and_then(|f| f.value.cell)) else { continue };
                writes.push((sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
            }
        }
    }
    if writes.is_empty() {
        return Ok(0);
    }
    let outcomes = doc.write_batch(writes)?;
    Ok(outcomes.into_iter().filter(|outcome| *outcome == WriteOutcome::Written).count())
}

/// Writes the numbers over the `Width` and `Height` of the member at `member` that are ties to the group it is directly in, in the form this module writes: the
/// member then keeps its size when that group is resized. A formula of any other form stays. → whether a cell was written.
pub(in crate::draw) fn untie_size(doc: &mut Document, member: &ShapeRef) -> Result<bool, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let Some(up) = member.path.split_last().map(|(_, up)| up).filter(|up| !up.is_empty()) else { return Ok(false) };
        let group = ShapeRef { owner: member.owner, path: up.to_vec() };
        let (Some(group_id), Some(shape)) = (doc.shape(&group).map(|g| g.id), doc.shape(member)) else { return Ok(false) };
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(member.clone());
        for (name, axis, _) in TIED.into_iter().filter(|(_, _, is_size)| *is_size) {
            note_work(1);
            let local = shape.sheet.cells.get(&CellName::new(name));
            if !matches!(local.map(|cell| &cell.formula), Some(FormulaSlot::Local(f)) if is_tie_along(&f.source, group_id, axis)) {
                continue;
            }
            let addr = CellAddr::direct(name);
            let found = reader.resolver().resolve(&sheet, &addr);
            let Some(cell) = held_cell(local, found.as_ref().and_then(|f| f.value.cell)) else { continue };
            writes.push((sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
        }
    }
    if writes.is_empty() {
        return Ok(false);
    }
    Ok(doc.write_batch(writes)?.contains(&WriteOutcome::Written))
}

/// The cells of `members`, shapes directly in the group `group_id`, that are ties to it: the cells whose own formula is of the form
/// this module writes, the four of [`TIED`] and those of the member's own `Geometry` rows. A cell with another formula is no tie, and a cell with none is none.
pub(crate) fn ties_to(doc: &Document, group_id: u32, members: &[ShapeRef]) -> Vec<Tie> {
    let mut found = Vec::new();
    for at in members {
        note_work(1);
        let Some(shape) = doc.shape(at) else { continue };
        for (name, axis, _) in TIED {
            note_work(1);
            let local = shape.sheet.cells.get(&CellName::new(name));
            if let Some(FormulaSlot::Local(f)) = local.map(|cell| &cell.formula)
                && is_tie_to(&f.source, group_id)
            {
                found.push(Tie { at: at.clone(), addr: CellAddr::direct(name), axis });
            }
        }
        row_ties(at, shape, group_id, &mut found);
    }
    found
}

/// Adds the ties of the cells of the member's own `Geometry` rows to `found`.
fn row_ties(at: &ShapeRef, shape: &Shape, group_id: u32, found: &mut Vec<Tie>) {
    for section in shape.sheet.sections.iter().filter(|s| !s.del && s.name.as_str() == "Geometry") {
        for row in section.rows.iter().filter(|r| !r.del) {
            let Some(ix) = row.ix else { continue };
            for (name, cell) in row.cells.iter() {
                if let FormulaSlot::Local(f) = &cell.formula
                    && let Some(axis) = tied_axis(&f.source, group_id)
                {
                    note_work(1);
                    let addr = CellAddr::in_row("Geometry", section.ix, RowKey::Ix(ix), name.as_str());
                    found.push(Tie { at: at.clone(), addr, axis });
                }
            }
        }
    }
}

/// Gives a member of the group `group_id` back the ties an edit of its points wrote over. Each pair of `moved` is a tie as it was, in `before`, and
/// where its cell is now; a cell the edit left, or took away with its row, is left. One that holds the number it held is the cell it was again, and one with another
/// number is tied with a new share of `extent`, the group's size. → the first cell that no share of the group's size can keep tied, for the caller to refuse the edit.
pub(in crate::draw) fn keep_ties(
    doc: &mut Document,
    before: &Document,
    group_id: u32,
    moved: &[(Tie, Tie)],
    extent: (f64, f64),
) -> Result<Option<CellAddr>, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut again: Vec<Tie> = Vec::new();
    for (was, now) in moved {
        note_work(1);
        let old = before.shape(&was.at).and_then(|shape| held_by(shape, &was.addr));
        let cell = doc.shape(&now.at).and_then(|shape| held_by(shape, &now.addr));
        let (Some(old), Some(cell)) = (old, cell) else { continue };
        if cell.formula == old.formula {
            continue;
        }
        let number = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
        let held = match (number(old), number(cell)) {
            (Some(a), Some(b)) if (a - b).abs() <= SAME_NUMBER => Some(old.clone()),
            // The edit may have written a formula of the member's own (a row as a share of its box), which `retie` would take for data to keep: the number
            // is held first, and `retie` ties that.
            _ => {
                again.push(now.clone());
                held_cell(Some(cell), None)
            }
        };
        if let Some(held) = held {
            let write = CellWrite { addr: now.addr.clone(), edit: CellEdit::Cell(held), origin: WriteOrigin::Drawing };
            writes.push((SheetRef::Shape(now.at.clone()), write));
        }
    }
    if !writes.is_empty() {
        doc.write_batch(writes)?;
    }
    retie(doc, group_id, &again, extent)?;
    let lost = |tie: &&Tie| {
        let formula = doc.shape(&tie.at).and_then(|shape| held_by(shape, &tie.addr)).map(|cell| &cell.formula);
        !matches!(formula, Some(FormulaSlot::Local(f)) if is_tie_to(&f.source, group_id))
    };
    Ok(again.iter().find(lost).map(|tie| tie.addr.clone()))
}

/// Writes the ties again for a group whose size is now `extent` (`Width`, `Height`): each cell of `ties` keeps the number it holds and is given the factor
/// that takes the group's new size to it (the members stay where they are while the group around them is refitted). A cell that no factor
/// can reach (a group of no extent along its axis, a factor out of range) holds its number as a value of its own: the old formula would give another number
/// once the group's size is worked out. Nothing written here is worked out again, as in [`tie_to_group`]. → how many cells were written.
pub(crate) fn retie(doc: &mut Document, group_id: u32, ties: &[Tie], extent: (f64, f64)) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::with_capacity(ties.len());
    {
        let reader = Reader::new(doc);
        for tie in ties {
            note_work(1);
            let Some(shape) = doc.shape(&tie.at) else { continue };
            let sheet = SheetRef::Shape(tie.at.clone());
            let addr = tie.addr.clone();
            let found = reader.resolver().resolve(&sheet, &addr);
            let found = found.as_ref().and_then(|f| f.value.cell);
            let local = held_by(shape, &addr);
            let along = if tie.axis == Axis::X { extent.0 } else { extent.1 };
            let Some(cell) = tied_cell(local, found, group_id, tie.axis, along, Some(group_id)).or_else(|| held_cell(local, found)) else { continue };
            writes.push((sheet, CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
        }
    }
    if writes.is_empty() {
        return Ok(0);
    }
    let outcomes = doc.write_batch(writes)?;
    Ok(outcomes.into_iter().filter(|outcome| *outcome == WriteOutcome::Written).count())
}

/// The cell as a plain value: the number it holds (its own, or the one it is found to have) and its unit, with what else it held. `None` for a cell that holds
/// no value.
fn held_cell(local: Option<&Cell>, found: Option<&Cell>) -> Option<Cell> {
    let value: Value = local.and_then(|cell| cell.value.clone()).or_else(|| found.and_then(|cell| cell.value.clone()))?;
    let unit = local.and_then(|cell| cell.unit.clone()).or_else(|| found.and_then(|cell| cell.unit.clone())).unwrap_or_else(|| Arc::from("IN"));
    let mut cell = Cell::constant(value);
    cell.unit = Some(unit);
    if let Some(local) = local {
        cell.raw = local.raw.clone();
        cell.extra = local.extra.clone();
    }
    Some(cell)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/nested/tests.rs"]
mod tests;
