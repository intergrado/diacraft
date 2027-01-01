//! What a placed instance holds and what is settled after it is on the page: its sheet, its listed members, and what reads its cells.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, Document, Master, Shape, ShapeList, ShapeRef, Sheet, SheetRef};

use crate::draw::drop_scale::{self, ScaledSize, exact_length, factor_cell};
use crate::draw::{Follow, Problem, below, charge_all, checked, localise_geometry, scale_members_of, settle, tie_to_group};

use super::{Layout, fix_pins, length, members};

/// A cell written on a shape below the instance: its path below the instance and the cell's name.
type Written = (Vec<u32>, &'static str);

/// A line below the instance: its path below the instance and its ends.
type Line = (Vec<u32>, [f64; 4]);

/// The instance's own sheet: its cells, the exact cells of a drop beyond the range of eight, and its `DropOnPageScale`.
pub(super) fn instance_sheet(plan: &Layout) -> Result<Sheet, Problem> {
    let mut sheet = Sheet::default();
    for (cell, value) in &plan.cells {
        sheet.cells.insert(CellName::new(cell), length(checked(cell, *value)?));
    }
    for (cell, value) in &plan.exact {
        sheet.cells.insert(CellName::new(cell), exact_length(checked(cell, *value)?));
    }
    put_sizes(&mut sheet, &plan.sizes)?;
    if let Some(factor) = plan.factor {
        sheet.cells.insert(CellName::new("DropOnPageScale"), factor_cell(factor));
    }
    Ok(sheet)
}

/// Puts in `sheet` the cells that the scaled sizes write.
fn put_sizes(sheet: &mut Sheet, sizes: &[ScaledSize]) -> Result<(), Problem> {
    for (name, cell) in sizes {
        if let Some(cell) = cell {
            sheet.set_cell(&CellAddr::direct(name), cell.clone()).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    Ok(())
}

/// The names of the size cells written.
fn written_sizes(sizes: &[ScaledSize]) -> impl Iterator<Item = &'static str> + '_ {
    sizes.iter().filter(|(_, cell)| cell.is_some()).map(|(name, _)| *name)
}

/// The instance's members, listed as a file lists them, and the cells and lines written on them.
pub(super) fn list_members(master: &Master, plan: &Layout, next: &mut u32, fields: bool) -> Result<(ShapeList, Vec<Written>, Vec<Line>), Problem> {
    // Every cell written, with the path below the instance of the shape it is on.
    let mut written: Vec<Written> = plan
        .cells
        .iter()
        .chain(&plan.exact)
        .map(|(cell, _)| (Vec::new(), *cell))
        .chain(written_sizes(&plan.sizes).map(|cell| (Vec::new(), cell)))
        .chain(plan.factor.map(|_| (Vec::new(), "DropOnPageScale")))
        .collect();
    // The lines among them (the instance and its members) and their ends, with the path below the instance of the shape.
    let mut lines: Vec<Line> = plan.ends.map(|e| (Vec::new(), e)).into_iter().collect();
    if plan.members.is_empty() {
        // One top-level shape: its members are its own descendants, when there are few enough.
        let live = master.shapes.iter().position(|s| !s.del);
        let children = match live.and_then(|at| master.shapes.get(at)) {
            Some(shape) if plan.shapes > 1 => members(&shape.children, next, 1, fields)?,
            _ => ShapeList::new(),
        };
        return Ok((children, written, lines));
    }
    let mut listed: Vec<Arc<Shape>> = Vec::with_capacity(plan.members.len());
    for member in &plan.members {
        let Some(of) = master.shapes.get(member.of) else { continue };
        // The one index the member has below the instance, for the cells written and for the pins checked alike: its place in `listed`.
        let slot = u32::try_from(listed.len()).unwrap_or(u32::MAX);
        if let Some(ends) = member.ends {
            lines.push((vec![slot], ends));
        }
        let member_id = *next;
        *next = (*next).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        let mut shape = Shape::new(member_id);
        shape.kind = of.kind.clone();
        shape.master_shape = Some(of.id);
        let mut sheet = Sheet::default();
        for (cell, value) in &member.cells {
            sheet.cells.insert(CellName::new(cell), length(checked(cell, *value)?));
            written.push((vec![slot], *cell));
        }
        for (cell, value) in &member.exact {
            sheet.cells.insert(CellName::new(cell), exact_length(checked(cell, *value)?));
            written.push((vec![slot], *cell));
        }
        put_sizes(&mut sheet, &member.sizes)?;
        written.extend(written_sizes(&member.sizes).map(|cell| (vec![slot], cell)));
        if let Some(factor) = member.factor {
            sheet.cells.insert(CellName::new("DropOnPageScale"), factor_cell(factor));
            written.push((vec![slot], "DropOnPageScale"));
        }
        shape.sheet = Arc::new(sheet);
        if member.below && !of.children.is_empty() {
            shape.children = members(&of.children, next, 2, fields)?;
        }
        listed.push(Arc::new(shape));
    }
    Ok((ShapeList::from_vec(listed), written, lines))
}

/// Works out again what reads the instance's cells, fixes the pins of its lines, ties its members to its frame and localises their geometry.
#[expect(clippy::too_many_arguments, reason = "the place, the layout and its written cells are all needed to settle the instance")]
pub(super) fn settle_instance(
    doc: &mut Document,
    page: u32,
    at: &ShapeRef,
    plan: &Layout,
    written: &[Written],
    lines: &[Line],
    (x, y): (f64, f64),
    follow: Follow,
) -> Result<(), Problem> {
    // What reads a cell the instance now holds is worked out again: a formula inherited from the master that reads `PinX`, or the pin and size of
    // a line that read its ends.
    let below_at = |below: &[u32], cell: &str| {
        let mut path = at.clone();
        path.path.extend(below.iter().copied());
        (SheetRef::Shape(path), CellAddr::direct(cell))
    };
    // A drop of many (`Follow::Unsettled`) leaves what reads the new cells to the one settle of its caller. A scaled drop and one with lines are worked out here all the same: the pins
    // below are set from the numbers worked out.
    let now = follow != Follow::Unsettled || plan.ratio.is_some() || !lines.is_empty();
    let before = plan.ratio.map(|_| doc.clone());
    let member_lines = carry_members(doc, at, plan)?;
    if now {
        drop_scale::recalculate(doc, page, written.iter().map(|(below, cell)| below_at(below, cell)).collect())?;
    }
    // Then the pins of the lines, set where a number the master holds has gone stale, and what reads them is worked out in turn.
    let fixed = fix_pins(doc, page, at, lines)?;
    drop_scale::recalculate(doc, page, fixed.iter().map(|(below, cell)| below_at(below, cell)).collect())?;
    // A shape of one box that was scaled has its pin put where the new box has its middle at the drop point: the local pin is the master's formula, which follows the size and which
    // the drop does not write.
    if plan.ratio.is_some() && plan.members.is_empty() && plan.ends.is_none() {
        drop_scale::recentre(doc, page, at, (x, y))?;
    }
    // The members of a master of several shapes are in the instance's frame, which the master has no shape of: their size and pin are formulas of the
    // instance, as a file's nested shapes are. The members of a master of one group shape inherit its
    // formulas and hold nothing (absent or `Inh` on 94% of the members of an instance).
    if !plan.members.is_empty() {
        let (id, count) = doc.shape(at).map_or((0, 0), |shape| (shape.id, shape.children.len()));
        let members: Vec<ShapeRef> = (0..count).filter_map(|k| u32::try_from(k).ok()).map(|k| at.child(k)).collect();
        tie_to_group(doc, id, at, &members, None)?;
    }
    // Each member listed carries the geometry of the master shape it stands for (so that a reader that does not
    // know the master draws the members). The instance does not: it is on the page, and holds only what differs. A master whose members' geometry is
    // more than one command copies is dropped with them listed and none copied (MS-VSDX lets an instance hold only what differs): a drop is not
    // refused for it.
    let listed = below(doc, at);
    if charge_all(doc, &listed).is_ok() {
        localise_geometry(doc, page, &listed)?;
    }
    // A line among the members that the stretch carried has its route made again.
    if let Some(before) = before.filter(|_| !member_lines.is_empty()) {
        settle(doc, &before, page, &[], &member_lines)?;
    }
    // **The instance holds the answers the drawing gives it**: the cells of the instance and its members
    // whose formula calls `DOCLASTSAVE` or `CONTAINERSHEETREF` are worked out, with what reads them, and each answer that differs from the master's
    // cache is the instance's own cell, `F` `Inh` with the new value, as the file that is saved after the drop holds it. A trial instance (Change
    // Shape's) is no drop on a page.
    if follow != Follow::Never {
        drop_scale::recalculate(doc, page, diacraft_calc::answering_cells(doc, at))?;
    }
    Ok(())
}

/// Carries what the members of a group that a drop beyond the range of eight scaled hold as plain numbers by the stretch of their group, as a resize does and at every depth:
/// a master made of a group of drawn shapes holds the size and the place of each as numbers. → the lines among them. Nothing for any other drop.
fn carry_members(doc: &mut Document, at: &ShapeRef, plan: &Layout) -> Result<Vec<u32>, Problem> {
    let mut lines = Vec::new();
    let Some(ratio) = plan.ratio else { return Ok(lines) };
    // The groups the drop sized, each with the sizes it wrote: the instance, or for a master of several shapes the members that stand for them.
    let groups: Vec<(ShapeRef, &[ScaledSize])> = if plan.members.is_empty() {
        vec![(at.clone(), &plan.sizes)]
    } else {
        plan.members.iter().zip(0_u32..).map(|(member, slot)| (at.child(slot), member.sizes.as_slice())).collect()
    };
    let mut left = plan.shapes;
    for (group, sizes) in groups {
        // A size is scaled whether a number is written for it or it is a `BOUND` that follows by itself.
        let by = |name: &str| if sizes.iter().any(|(scaled, _)| *scaled == name) { ratio } else { 1.0 };
        scale_members_of(doc, &group, (1.0, 1.0), (by("Width"), by("Height")), &mut left, &mut lines)?;
    }
    Ok(lines)
}
