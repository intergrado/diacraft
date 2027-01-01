//! The structures of a page that an earlier version drew take the calls of a theme when a theme is chosen for the page (`docs/commands/themes.md`): the containers, the flowcharts with
//! lanes and the pools, which stand for no master (`draw::container`), and the instances of the built-in masters that ask a theme now and did not: the cards of an organization chart and the Cloud Groups.
//!
//! **An instance takes them through its master**, as it follows the `Theme` style: the shape of the master takes the call where it holds exactly the colour that is the call's own. Where that
//! would change an instance that the command leaves alone, on a locked layer or on another page with a theme, the instances of the page take the calls themselves. A colour that a person gave an instance
//! or the drawing's master stays.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, Master, Owner, RowKey, Shape, ShapeRef, SheetRef};

use super::masters::{Census, Families, MasterShape, can_follow};
use crate::draw::container::{take_calls, wants_calls};
use crate::draw::layers::Locks;
use crate::draw::worked::Worked;
use crate::draw::{Problem, shape_mut};
use crate::formatting::Rgb;
use crate::stencil::theme_call::{self, holds_only};
use crate::stencil::{self, MasterSpec, Units};

/// The most shapes of a master that are compared with the built-in one: those that ask a theme are the first few of it.
const MAX_PARTS: usize = 32;

/// The structures of a page that are to be asked, found while the page is planned.
#[derive(Default)]
pub(super) struct Asked {
    /// The places of the parts that stand for no master.
    parts: Vec<Vec<u32>>,
    /// The instances of masters that ask a theme now, each with the `ID` of its master.
    instances: Vec<(Vec<u32>, u32)>,
    /// The masters with an instance on a locked layer.
    kept: BTreeSet<u32>,
    /// Whether a master of the drawing asks a theme now and does not in the drawing, by its `ID`.
    known: HashMap<u32, bool>,
}

/// What a shape of a master takes: its place in the master, and its cells.
struct PartCalls {
    path: Vec<u32>,
    id: u32,
    cells: Vec<(CellAddr, Cell)>,
}

impl Asked {
    /// Notes the shape at `path` of `page` where it is to be asked. → whether it is on a locked layer, and so passed over.
    pub(super) fn note(
        &mut self,
        doc: &Document,
        page: u32,
        (path, shape): (&[u32], &Shape),
        locks: &mut Locks,
        worked: &Worked<'_>,
    ) -> Result<bool, Problem> {
        let instance = shape.master.filter(|master| *self.known.entry(*master).or_insert_with(|| !calls_of(doc, *master).is_empty()));
        if instance.is_none() && !wants_calls(shape) {
            return Ok(false);
        }
        let at = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() });
        if locks.of(worked, page, shape, at)?.is_some() {
            self.kept.extend(instance);
            return Ok(true);
        }
        match instance {
            Some(master) => self.instances.push((path.to_vec(), master)),
            None => self.parts.push(path.to_vec()),
        }
        Ok(false)
    }
}

/// The structures that the plans found take the calls. `covered` are the pages whose every shape was planned. → the pages whose shapes changed.
pub(super) fn take(doc: &mut Document, found: &[(u32, Asked)], covered: &[u32]) -> Result<Vec<u32>, Problem> {
    let mut changed = Vec::new();
    let masters: BTreeSet<u32> = found.iter().flat_map(|(_, asked)| asked.instances.iter().map(|(_, master)| *master)).collect();
    let calls: BTreeMap<u32, Vec<PartCalls>> = masters.into_iter().map(|master| (master, calls_of(doc, master))).collect();
    let open = open_masters(doc, &calls, found, covered);
    for (master, parts) in calls.iter().filter(|(master, _)| open.contains(*master)) {
        for part in parts {
            write(doc, ShapeRef { owner: Owner::Master(*master), path: part.path.clone() }, &part.cells)?;
        }
    }
    for (page, asked) in found {
        let mut any = take_calls(doc, *page, &asked.parts)?;
        for (path, master) in &asked.instances {
            any = true;
            write_on_instance(doc, (*page, path), calls.get(master).map_or(&[], Vec::as_slice), open.contains(master))?;
        }
        if any {
            changed.push(*page);
        }
    }
    Ok(changed)
}

/// The masters whose shapes take the calls themselves: every instance that would show a theme by them is one the command reaches.
fn open_masters(doc: &Document, calls: &BTreeMap<u32, Vec<PartCalls>>, found: &[(u32, Asked)], covered: &[u32]) -> BTreeSet<u32> {
    if calls.is_empty() {
        return BTreeSet::new();
    }
    let mut wanted = Families::new();
    for (master, parts) in calls {
        for part in parts {
            wanted.insert(MasterShape { master: *master, path: part.path.clone() }, [true; 3]);
        }
    }
    let held = Families::new();
    let able = can_follow(doc, Census { wanted: wanted.clone(), covered, held: &held, themed: HashSet::new() });
    let refused: BTreeSet<u32> = wanted.keys().filter(|at| able.get(at) != Some(&[true; 3])).map(|at| at.master).collect();
    let kept: BTreeSet<u32> = found.iter().flat_map(|(_, asked)| asked.kept.iter().copied()).collect();
    calls.keys().copied().filter(|master| !refused.contains(master) && !kept.contains(master)).collect()
}

/// What the shapes of the drawing's master `id` take: the calls of the built-in master it is a copy of, where the drawing's holds the colour of the call alone, with the numbers that go with them. Nothing for
/// a master that is no built-in one, and for one whose shapes are others than those the built-in one has now.
fn calls_of(doc: &Document, id: u32) -> Vec<PartCalls> {
    let Some(held) = doc.master(id) else { return Vec::new() };
    let Some(new) = stencil::known_master(held).map(|(_, spec)| spec).filter(|spec| theme_call::is_a_structure(spec)).and_then(built) else {
        return Vec::new();
    };
    let mut calls = Vec::new();
    let mut work: Vec<(Vec<u32>, &Shape, &Shape)> =
        held.shapes.iter().zip(new.shapes.iter()).take(1).map(|(old, new)| (vec![0], &**old, &**new)).collect();
    while let Some((path, old, new)) = work.pop() {
        if old.children.len() != new.children.len() || old.kind != new.kind || calls.len() >= MAX_PARTS {
            return Vec::new();
        }
        let cells = part_calls(old, new);
        if !cells.is_empty() {
            calls.push(PartCalls { path: path.clone(), id: old.id, cells });
        }
        for (at, (old, new)) in old.children.iter().zip(new.children.iter()).enumerate() {
            let mut inside = path.clone();
            inside.push(u32::try_from(at).unwrap_or(u32::MAX));
            work.push((inside, old, new));
        }
    }
    calls
}

/// The master that DiaCraft makes of `spec` now.
fn built(spec: &MasterSpec) -> Option<Arc<Master>> {
    let mut doc = Document::new_blank();
    let id = stencil::ensure_master_in(&mut doc, spec, Units::Metric).ok()?;
    doc.masters.iter().find(|master| master.id == id).cloned()
}

/// The colour that a cell of a master that no theme has reached shows by a call of the theme, its own or its group's.
fn own_colour(cell: &Cell) -> Option<Rgb> {
    theme_call::own_colour(cell).or_else(|| theme_call::colour_of_the_group(cell))
}

/// The cells that `old`, a shape of the drawing's master, takes from the shape `new` that DiaCraft makes now.
fn part_calls(old: &Shape, new: &Shape) -> Vec<(CellAddr, Cell)> {
    let words = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let colours = [CellAddr::direct("LineColor"), CellAddr::direct("FillForegnd"), words];
    let mut cells: Vec<(CellAddr, Cell)> = Vec::new();
    for addr in colours {
        let Lookup::Found(call) = new.sheet.lookup(&addr) else { continue };
        let Some(own) = own_colour(call) else { continue };
        if let Lookup::Found(cell) = old.sheet.lookup(&addr)
            && holds_only(cell, own)
        {
            cells.push((addr, call.clone()));
        }
    }
    if !cells.is_empty() {
        let numbers = new.sheet.cells.iter().filter(|(name, _)| theme_call::is_number(name.as_str()));
        cells.extend(numbers.map(|(name, cell)| (CellAddr::direct(name.as_str()), cell.clone())));
    }
    cells
}

fn write(doc: &mut Document, at: ShapeRef, cells: &[(CellAddr, Cell)]) -> Result<(), Problem> {
    let mut sheet = doc.counted_mut(&SheetRef::Shape(at)).ok_or_else(|| Problem::failed("a shape that the theme reaches is not there"))?;
    for (addr, cell) in cells {
        sheet.set_cell(addr, cell.clone())?;
    }
    Ok(())
}

/// Writes the calls on the instance itself: each on the member that stands for the shape of the master, but over no colour of its own. Where the master holds them (`from_the_master`), only in place of
/// DiaCraft's own colour, which an `.odg` writes on the instance and which would cover the master's call.
fn write_on_instance(doc: &mut Document, (page, path): (u32, &[u32]), parts: &[PartCalls], from_the_master: bool) -> Result<(), Problem> {
    let Some(group) = doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.to_vec() }).map(|instance| instance.id) else { return Ok(()) };
    for part in parts {
        let Some(place) = member_for(doc, (page, path), part) else { continue };
        let Some(shape) = shape_mut(doc, page, &place) else { continue };
        let mut counted = shape.counted_sheet();
        for (addr, cell) in &part.cells {
            let own = own_colour(cell);
            let free = match counted.sheet.lookup(addr) {
                Lookup::Found(held) if own.is_some_and(|own| holds_only(held, own)) => true,
                Lookup::Found(held) => !from_the_master && (own.is_none() || matches!(held.formula, FormulaSlot::Inherit)),
                _ => !from_the_master,
            };
            if free {
                // (The formula names the group by its place in the master, which is another `ID` on the page.)
                let here = theme_call::colour_of_the_group(cell).map(|own| theme_call::words_of_the_group(group, own));
                counted.set_cell(addr, here.unwrap_or_else(|| cell.clone())).map_err(|e| Problem::failed(e.to_string()))?;
            }
        }
    }
    Ok(())
}

/// The place of the shape in the instance at `path` that stands for `part` of its master: the instance itself for the master's first shape, and else the member that names it, at any depth.
fn member_for(doc: &Document, (page, path): (u32, &[u32]), part: &PartCalls) -> Option<Vec<u32>> {
    if part.path.len() == 1 {
        return Some(path.to_vec());
    }
    let instance = doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.to_vec() })?;
    let mut work: Vec<(Vec<u32>, &Shape)> = vec![(path.to_vec(), instance)];
    while let Some((at, shape)) = work.pop() {
        if shape.master_shape == Some(part.id) && !shape.del && at.len() > path.len() {
            return Some(at);
        }
        // (A shape with a master of its own stands for shapes of that one.)
        if at.len() > path.len().saturating_add(part.path.len()) || (at.len() > path.len() && shape.master.is_some()) {
            continue;
        }
        for (n, child) in shape.children.iter().enumerate() {
            let mut inside = at.clone();
            inside.push(u32::try_from(n).unwrap_or(u32::MAX));
            work.push((inside, child));
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/theme/structures/tests.rs"]
mod tests;
