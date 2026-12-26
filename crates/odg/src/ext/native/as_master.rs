//! **The item that says which `Geometry` sections of a shape are its master's**, written in the place of the sections: of a new shape, and again of a shape of the file.
//!
//! Whether a section is the master's is asked here of the shape and of the drawing's master, whatever the caller made the shape from: each cell has to be what a read of the item
//! gives. A section that is not is carried whole beside the item, and so is every section when no item can be written.

mod counterpart;
mod said_item;

pub(crate) use counterpart::Counterpart;
pub(crate) use said_item::SaidItem;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Cells, FormulaSlot, Row, Section, Shape, Value};

use crate::ext::as_master::{SectionWay, ValueWay};
use crate::ext::fingerprint::{Fp, master_frame_fp, master_geometry_fp};
use crate::ext::frame_as_master::FrameCell;
use crate::ext::payload::Tier2;
use crate::read::kept::master_geometry::Wanted;

/// The name of the sections of an outline.
const GEOMETRY: &str = "Geometry";

/// What one save has found of the outlines and the frames of its masters, each thing once. What it was found of is held here, so that no other is ever at the address of one.
#[derive(Clone, Debug, Default)]
pub(crate) struct MasterOutlines {
    /// The stamps of the masters' shapes.
    stamps: HashMap<usize, (Arc<Shape>, Fp)>,
    /// Those of the formulas of their frames.
    frame_stamps: HashMap<usize, (Arc<Shape>, Fp)>,
    /// The values a shape's section says over the master's; none for a section that is not the master's.
    values: HashMap<(usize, usize), (Held, Values)>,
    /// The masters' shapes that an item of the save may name, which a reader reads twice: known before the document file is planned ([`MasterOutlines::may_name`]).
    pub named: Wanted,
    /// The cells and rows looked at.
    pub steps: usize,
}

/// Two sections, held so that no other is ever at the address of one of them.
type Held = [Arc<Section>; 2];

/// The values that a section says over its master's; none for a section that is not the master's.
type Values = Option<Vec<ValueWay>>;

impl MasterOutlines {
    /// Notes the masters' shapes that an item of `shapes`, the shapes whose data the save writes, may name. **None that an item names is left out**: an item needs a section with no formula of
    /// the shape's own, or a cell of the frame that inherits. The document file is checked before the shapes are written, when the items are not made yet.
    pub(crate) fn may_name<'s>(&mut self, shapes: impl Iterator<Item = &'s Arc<Shape>>) {
        self.named = Wanted::default();
        let mut looked: HashMap<usize, bool> = HashMap::new();
        for shape in shapes.filter(|shape| shape.master.is_some() || shape.master_shape.is_some()) {
            let mut outlines = shape.sheet.sections.iter().filter(|section| is_outline(section));
            let may = outlines.any(|section| {
                self.steps = self.steps.saturating_add(1);
                *looked.entry(Arc::as_ptr(section) as usize).or_insert_with(|| {
                    let mut cells = section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values()));
                    cells.all(|cell| {
                        self.steps = self.steps.saturating_add(1);
                        !matches!(cell.formula, FormulaSlot::Local(_))
                    })
                })
            });
            let frame =
                || FrameCell::ALL.iter().any(|cell| shape.sheet.cells.get(cell.name()).is_some_and(|held| held.formula == FormulaSlot::Inherit));
            if (may || frame()) && shape.sheet.cell("BeginX").is_none() {
                self.named.add(shape.master, shape.master_shape);
            }
        }
    }

    fn stamp(&mut self, shape: &Arc<Shape>) -> Fp {
        self.stamps.entry(Arc::as_ptr(shape) as usize).or_insert_with(|| (Arc::clone(shape), master_geometry_fp(shape))).1
    }

    /// The stamp of the formulas of the frame of a master's shape.
    pub(super) fn frame_stamp(&mut self, shape: &Arc<Shape>) -> Fp {
        self.frame_stamps.entry(Arc::as_ptr(shape) as usize).or_insert_with(|| (Arc::clone(shape), master_frame_fp(shape))).1
    }

    /// The numbers of the outlines of `shape` that an item can say are those of `master`, the shape of the master that it stands for: a reader takes the master's for them.
    pub(crate) fn of_the_master(&mut self, shape: &Shape, master: &Shape) -> HashSet<Option<u32>> {
        let (own, theirs) = (by_number(shape), by_number(master));
        let both = own.into_iter().filter_map(|(ix, own)| Some((ix, own?, theirs.get(&ix).copied().flatten()?)));
        both.filter_map(|(ix, own, theirs)| self.values(own, theirs).map(|_| ix)).collect()
    }

    /// The values the section `own` has over the master's `theirs`, less the master's own at the end; `None` when a read of them would give another section.
    fn values(&mut self, own: &Arc<Section>, theirs: &Arc<Section>) -> Option<Vec<ValueWay>> {
        let key = (Arc::as_ptr(own) as usize, Arc::as_ptr(theirs) as usize);
        if let Some((_, known)) = self.values.get(&key) {
            self.steps = self.steps.saturating_add(1);
            return known.clone();
        }
        let cells = theirs.rows.iter().map(|row| row.cells.len()).fold(theirs.cells.len(), usize::saturating_add);
        self.steps = self.steps.saturating_add(cells).saturating_add(theirs.rows.len());
        let found = values(own, theirs);
        self.values.insert(key, ([Arc::clone(own), Arc::clone(theirs)], found.clone()));
        found
    }
}

/// Whether the outlines that the item of `t` says are the master's are in `read`, the shape the file made gives: each one the shape holds, cell by cell by its formula and value, none that it
/// leaves to its master, and none that nothing says. Each cell is a step.
pub(super) fn reads_back(t: &Tier2, read: &Shape, steps: &mut u64) -> Result<(), &'static str> {
    let Some(item) = &t.as_master else { return Ok(()) };
    let mut said: HashMap<Option<u32>, &Arc<Section>> = t.of_master.iter().map(|section| (section.ix, section)).collect();
    let carried: HashSet<Option<u32>> = t.sections.iter().filter(|section| is_outline(section)).map(|section| section.ix).collect();
    let left: HashSet<Option<u32>> =
        item.sections.iter().filter(|way| matches!(way, SectionWay::Inherits(_))).map(SectionWay::ix).filter(|ix| !carried.contains(ix)).collect();
    for section in read.sheet.sections.iter().filter(|section| is_outline(section)) {
        *steps = steps.saturating_add(1);
        if left.contains(&section.ix) {
            return Err("an outline the shape leaves to its master");
        }
        match said.remove(&section.ix) {
            Some(own) if same(own, section, steps) => {}
            None if carried.contains(&section.ix) => {}
            _ => return Err("an outline that is its master's"),
        }
    }
    if said.is_empty() { Ok(()) } else { Err("an outline that is its master's, which is not in the file") }
}

fn is_outline(section: &Arc<Section>) -> bool {
    section.name.as_str() == GEOMETRY
}

/// The `Geometry` sections of `shape` by their number, with none for a number that two have.
fn by_number(shape: &Shape) -> HashMap<Option<u32>, Option<&Arc<Section>>> {
    let mut out = HashMap::new();
    for section in shape.sheet.sections.iter().filter(|section| is_outline(section)) {
        out.entry(section.ix).and_modify(|held| *held = None).or_insert(Some(section));
    }
    out
}

fn values(own: &Section, theirs: &Section) -> Option<Vec<ValueWay>> {
    let marked = !own.raw.is_empty() || !own.passthrough.is_empty() || own.ext.get().is_some();
    if marked || own.del != theirs.del || own.rows.len() != theirs.rows.len() {
        return None;
    }
    let mut out = Vec::new();
    of_cells(&own.cells, &theirs.cells, &mut out)?;
    for (row, master) in own.rows.iter().zip(theirs.rows.iter()) {
        if !is_plain(row) || (&row.name, row.ix, &row.row_type, row.del) != (&master.name, master.ix, &master.row_type, master.del) {
            return None;
        }
        of_cells(&row.cells, &master.cells, &mut out)?;
    }
    let said = out.iter().rposition(|value| *value != ValueWay::Masters).map_or(0, |last| last.saturating_add(1));
    out.truncate(said);
    Some(out)
}

/// Whether a row holds nothing beside its key, its type and its cells.
fn is_plain(row: &Row) -> bool {
    row.local_name.is_none() && row.raw.is_empty() && row.passthrough.is_empty() && row.ext.get().is_none()
}

/// Puts into `out` the value of each cell of the master, in their order.
fn of_cells(own: &Cells, theirs: &Cells, out: &mut Vec<ValueWay>) -> Option<()> {
    if own.keys().any(|name| !theirs.contains_key(name)) {
        return None;
    }
    for (name, master) in theirs.iter() {
        out.push(of_cell(own.get(name), master)?);
    }
    Some(())
}

/// What the cell `own` of a shape has as its value over the master's cell of its name; `None` when a read would give another cell.
fn of_cell(own: Option<&Cell>, master: &Cell) -> Option<ValueWay> {
    let says_nothing = master.formula == FormulaSlot::Absent && master.value.is_none();
    let Some(own) = own else { return says_nothing.then_some(ValueWay::Masters) };
    // An inherited cell that says no unit has its master's.
    let other_unit = own.unit != master.unit && !(own.formula == FormulaSlot::Inherit && own.unit.is_none());
    if says_nothing || own.error.is_some() || own.extra.is_some() || !own.raw.is_empty() || other_unit {
        return None;
    }
    if !matches!(master.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) {
        return (own.formula == master.formula && own.value == master.value).then_some(ValueWay::Masters);
    }
    if own.formula != FormulaSlot::Inherit {
        return None;
    }
    match own.value.as_ref().map(Value::text) {
        _ if own.value == master.value => Some(ValueWay::Masters),
        None => Some(ValueWay::Missing),
        Some("") => None,
        Some(text) => Some(ValueWay::Own(text.to_owned())),
    }
}

/// Whether the file gives the section back: the rows by key and type, and each cell by its formula and its value.
fn same(own: &Section, read: &Section, steps: &mut u64) -> bool {
    let cells = |own: &Cells, read: &Cells, steps: &mut u64| {
        *steps = steps.saturating_add(own.len() as u64);
        own.len() == read.len()
            && own.iter().zip(read.iter()).all(|((name, own), (read_name, read))| {
                name == read_name && own.formula == read.formula && own.value == read.value && read.error.is_none() && read.extra.is_none()
            })
    };
    own.del == read.del
        && own.rows.len() == read.rows.len()
        && cells(&own.cells, &read.cells, steps)
        && own.rows.iter().zip(read.rows.iter()).all(|(own, read)| {
            (&own.name, own.ix, &own.row_type, own.del) == (&read.name, read.ix, &read.row_type, read.del) && cells(&own.cells, &read.cells, steps)
        })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/native/as_master/tests.rs"]
mod tests;
