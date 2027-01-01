//! What an Update does to the instances of a master that is one shape or one group before it or after it, and several loose shapes on the other side.
//!
//! An instance of a master of one shape is that shape, and an instance of a master of several is a group with a member for each. Where the master goes from one to the other, the instance
//! takes the other form: [`spread`] makes the shape a group, [`gather`] makes the group a shape. Both keep the `ID`, so that connectors, containers, data links and comments still find it,
//! and both leave the instance's pin where it is on the page ([`pins_of`]).

mod gather;
mod glue;
mod spread;
mod stance;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, Shape, ShapeList};

use super::UpdateCaps;
use super::places::{Dropped, Written, near};
use super::refresh::{Change, Located, Plan, too_many};
use crate::draw::Problem;
use crate::draw::remap::remap_sheet;
use crate::stencil::MAX_LISTED_MEMBERS;

/// The most cells of place, size and pose that one shape is given.
const VALUES_EACH: usize = 11;

/// Which of the two forms the instances go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// The master had one shape and has several now.
    Spread,
    /// The master had several shapes and has one now.
    Gather,
}

/// The change of form of the instances of one master.
pub(super) struct Recast {
    way: Way,
    /// The drop of the side that has several shapes: the new master when spreading, the old one when gathering.
    drop: Dropped,
    master: u32,
    /// The `ID` of the shape of the side that has one.
    shape: u32,
    /// Whether the other side has that shape too.
    stayed: bool,
    /// How many shapes a new drop of the one shape lists below it, which a gathering gives an instance that has no member of it.
    brought: usize,
    /// For each page, the first `ID` that is free for the shapes the instances are given.
    free: BTreeMap<u32, u32>,
}

impl Recast {
    /// The change of form that the Update of `master` of `doc` to the shapes `shapes`, whose styles are those of `window`, makes: none when the master is one shape on both sides or on neither,
    /// and none for one whose side of several cannot be dropped.
    pub(super) fn of(doc: &Document, window: &Document, master: &Master, shapes: &ShapeList) -> Option<Recast> {
        let ids = |list: &ShapeList| list.iter().filter(|shape| !shape.del).map(|shape| shape.id).collect::<Vec<u32>>();
        let (before, after) = (ids(&master.shapes), ids(shapes));
        let several = |list: &[u32]| (2..=MAX_LISTED_MEMBERS).contains(&list.len());
        let (way, one, many) = match (before.as_slice(), after.as_slice()) {
            ([one], many) if several(many) => (Way::Spread, *one, many),
            (many, [one]) if several(many) => (Way::Gather, *one, many),
            _ => return None,
        };
        let drop = match way {
            Way::Spread => {
                let mut changed = master.clone();
                changed.edit_shapes(|list| *list = shapes.clone());
                Dropped::of(window, &changed)?
            }
            Way::Gather => Dropped::of(doc, master)?,
        };
        let stayed = many.contains(&one);
        let brought = match way {
            Way::Gather => shapes.iter().find(|shape| shape.id == one && !shape.del).map_or(0, |shape| shapes_in(&shape.children)),
            Way::Spread => 0,
        };
        Some(Recast { way, drop, master: master.id, shape: one, stayed, brought, free: BTreeMap::new() })
    }

    /// What the instances in `found` become, counted before anything is written, past `caps` refused in words. `ids` says, for a page, the highest `ID` the page has had and how many shapes
    /// it holds. `top` is the shape every instance stands for itself after the Update.
    pub(super) fn plan(
        &mut self,
        doc: &Document,
        old: &Master,
        found: Vec<Located>,
        ids: &dyn Fn(u32) -> (u32, usize),
        caps: &UpdateCaps,
    ) -> Result<Plan, Problem> {
        let (mut added, mut removed) = (0_usize, 0_usize);
        let (mut changes, mut highest, mut touched, mut counts) =
            (Vec::new(), BTreeMap::<u32, u32>::new(), BTreeMap::<u32, Vec<u32>>::new(), BTreeMap::<u32, usize>::new());
        for at in &found {
            let shape = doc.shape(&at.at()).ok_or_else(|| Problem::failed("An instance went away while the update was worked out."))?;
            touched.entry(at.page).or_default().push(shape.id);
            let (high, count) = ids(at.page);
            let free = *self.free.entry(at.page).or_insert_with(|| high.saturating_add(1));
            let each = self.new_shapes(shape);
            let going = if self.way == Way::Gather { self.going(shape) } else { Vec::new() };
            let held = counts.entry(at.page).or_insert(count);
            *held = held.saturating_sub(going.len()).saturating_add(each);
            if *held > MAX_SHAPES_PER_PAGE {
                return Err(Problem::failed(format!("A page would hold more than {MAX_SHAPES_PER_PAGE} shapes: nothing was changed.")));
            }
            added = added.saturating_add(each);
            removed = removed.saturating_add(going.len());
            if !going.is_empty() {
                changes.push(Change::going(at.clone(), going));
            }
            if each > 0 {
                let last = highest.entry(at.page).or_insert_with(|| free.saturating_sub(1));
                *last = u32::try_from(each)
                    .ok()
                    .and_then(|each| last.checked_add(each))
                    .ok_or_else(|| Problem::failed("No shape ids are left on the page: nothing was changed."))?;
            }
            if added.saturating_add(removed) > caps.member_changes {
                return Err(too_many(old));
            }
        }
        let top = (self.way == Way::Gather).then_some(self.shape);
        Ok(Plan::recast(found, changes, (added, removed), highest, top, touched))
    }

    /// How many shapes `instance` is given: the members of the drop when it becomes a group, what a new drop of the one shape lists when it has no member of it, and none else.
    fn new_shapes(&self, instance: &Shape) -> usize {
        match self.way {
            Way::Spread => shapes_in(&self.drop.children),
            Way::Gather if self.survivor(instance).is_some() => 0,
            Way::Gather => self.brought,
        }
    }

    /// The member of `instance`, with its place, that a gathering makes the shape: the live one that stands for the shape of the side that has one, when the other side has that shape too. A
    /// person may have deleted it from the instance.
    fn survivor<'a>(&self, instance: &'a Shape) -> Option<(usize, &'a Arc<Shape>)> {
        if !self.stayed {
            return None;
        }
        instance.children.iter().enumerate().find(|(_, child)| !child.del && child.master.is_none() && child.master_shape == Some(self.shape))
    }

    /// How many values each instance is given, at most: the cells of place, size and pose of each of its shapes and of the group.
    pub(super) fn values(&self) -> usize {
        let members = shapes_in(&self.drop.children).max(self.brought);
        members.saturating_add(1).saturating_mul(VALUES_EACH)
    }

    /// The members of `instance` that a gathering takes away, by their places from the instance: all but the one that stayed and the data graphics that show the instance.
    fn going(&self, instance: &Shape) -> Vec<Vec<u32>> {
        let survivor = self.survivor(instance).map(|(k, _)| k);
        instance
            .children
            .iter()
            .enumerate()
            .filter(|(k, child)| !child.del && child.master.is_none() && child.master_shape.is_some() && Some(*k) != survivor)
            .filter_map(|(k, _)| Some(vec![u32::try_from(k).ok()?]))
            .collect()
    }

    /// Gives the instances at `found` of `doc` their other form; `before` is the drawing as the Update found it. → each one written.
    pub(super) fn write(&self, doc: &mut Document, before: &Document, found: &[Located]) -> Result<Vec<Written>, Problem> {
        let mut free = self.free.clone();
        let mut out = Vec::new();
        for at in found {
            let next = free.entry(at.page).or_insert(1);
            let shapes = match self.way {
                Way::Spread => spread::write(doc, before, self, at, next)?,
                Way::Gather => gather::write(doc, before, self, at, next)?,
            };
            if !shapes.is_empty() {
                out.push(Written { at: at.clone(), shapes });
            }
        }
        Ok(out)
    }
}

/// The pin of `instance` on its page, which an Update never moves, and a local pin that a person gave it: what both changes of form carry over. A local pin in the middle of the box in a
/// number is the drop's, and the middle is the new box's to give.
fn pins_of(instance: &Shape) -> Vec<(&'static str, Cell)> {
    let mut cells: Vec<(&'static str, Cell)> = ["PinX", "PinY"].into_iter().filter_map(|name| Some((name, own(instance, name)?.clone()))).collect();
    let number = |name: &str| own(instance, name).and_then(|cell| cell.value.as_ref()?.number());
    for (local, size) in [("LocPinX", "Width"), ("LocPinY", "Height")] {
        let Some(cell) = own(instance, local) else { continue };
        let formula = matches!(cell.formula, FormulaSlot::Local(_));
        let middle = number(local).zip(number(size)).is_some_and(|(local, size)| near(local, size / 2.0));
        if formula || !middle {
            cells.push((local, cell.clone()));
        }
    }
    cells
}

/// Makes the formulas of `shape`, and of what is inside it, that name the shape `from` name `to`: a shape that takes another form has another `ID`, and what a person moved inside it is tied to it.
fn rename_inside(shape: &mut Shape, from: u32, to: u32, depth: usize) {
    shape.sheet = remap_sheet(&shape.sheet, &HashMap::from([(from, to)]), false);
    if depth >= MAX_SHAPE_DEPTH || shape.children.is_empty() {
        return;
    }
    let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
    for member in members.iter_mut().filter(|member| !member.del) {
        rename_inside(Arc::make_mut(member), from, to, depth.saturating_add(1));
    }
    shape.edit_members(|list| *list = ShapeList::from_vec(members));
}

/// The cell `name` that `shape` holds of its own.
fn own<'a>(shape: &'a Shape, name: &str) -> Option<&'a Cell> {
    shape.sheet.cells.get(&CellName::new(name)).filter(|cell| !matches!(cell.formula, FormulaSlot::Inherit))
}

/// How many shapes `list` holds, the ones below them counted.
fn shapes_in(list: &ShapeList) -> usize {
    let mut count = 0_usize;
    let mut work: Vec<&ShapeList> = vec![list];
    while let Some(list) = work.pop() {
        for shape in list.iter().filter(|shape| !shape.del) {
            count = count.saturating_add(1);
            work.push(&shape.children);
        }
    }
    count
}
