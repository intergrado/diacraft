//! Making the instances of the masters that a delete takes plain shapes.
//!
//! An instance is a shape of a page, at any depth, whose `Master` is one of them. Its members stand for the master's shapes by `MasterShape` and
//! are made plain with it. A shape inside it with a `Master` of its own is none of its members: it is an instance of that master, made plain only
//! when that master goes too. A plain shape holds what its master gave it, so what all of them would be given is counted before any is written.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_calc::Budget;
use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, Owner, Resolver, Shape, ShapeList, ShapeRef, SheetRef};

use crate::calc_index::SharedSteps;
use crate::draw::{Problem, drop_markers, drop_scale, unlink_listed, unlink_work};
use crate::master_window::UpdateCaps;
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;

/// The cells, sections and rows a delete may write into shapes, for each member an Update may change: ten million by [`UpdateCaps::default`].
const WORK_PER_MEMBER: usize = 10;

/// The instances of the masters a delete takes, found on the pages of a document.
#[derive(Debug, Default)]
pub(crate) struct Instances {
    /// The number of instances of each master, by its `ID`.
    of_master: HashMap<u32, usize>,
    /// The instances of all the masters.
    total: usize,
    /// The members of those instances.
    members: usize,
    /// The cells, sections and rows their masters give the shapes found.
    work: usize,
    /// The shapes to make plain, one list for each outermost instance: the instance, then what is inside it that goes with it. Complete only while no cap is passed.
    groups: Vec<Vec<ShapeRef>>,
    /// The markers of deleted members inside them, which go with the link.
    markers: Vec<ShapeRef>,
    /// The first master whose shapes are more than a cap allows.
    past_cap: Option<u32>,
}

impl Instances {
    /// Looks for the instances of `masters` on every page of `doc`. Past a cap of `caps` it goes on counting and keeps no more places.
    pub(crate) fn find(doc: &Document, masters: &HashSet<u32>, caps: &UpdateCaps) -> Instances {
        let mut found = Instances::default();
        let res = Resolver::new(doc);
        for page in doc.pages.iter() {
            // For each level of the walk, the master that goes whose instance the shape is or is inside, and the place of that instance's list in `groups`.
            let mut inside: Vec<Option<(u32, usize)>> = Vec::new();
            each_shape(&page.shapes, |shape, path| {
                inside.truncate(path.len().saturating_sub(1));
                let around = inside.last().copied().flatten();
                // A `Master` of its own starts afresh; a member with none belongs to what holds it.
                let of = match shape.master {
                    Some(id) => masters.contains(&id).then(|| (id, around.map_or(found.groups.len(), |(_, list)| list))),
                    None => around,
                };
                inside.push(of);
                let instance = shape.master.is_some();
                let at = || ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
                if shape.del {
                    if around.is_some() {
                        found.markers.push(at());
                    }
                } else if let Some(of) = of.filter(|_| instance || shape.master_shape.is_some()) {
                    found.note(of, instance, at(), &res, caps);
                }
            });
        }
        found
    }

    /// How many instances the master `id` has.
    pub(crate) fn of(&self, id: u32) -> usize {
        self.of_master.get(&id).copied().unwrap_or(0)
    }

    /// How many instances the masters have together.
    pub(crate) fn total(&self) -> usize {
        self.total
    }

    /// The first master whose shapes are more than a cap allows.
    pub(crate) fn past_cap(&self) -> Option<u32> {
        self.past_cap
    }

    /// Makes every shape found a plain shape, each with the cells and text its master gave it, and works the pages out again. `doc` is a copy
    /// that the caller drops on an error.
    pub(crate) fn unlink(&self, doc: &mut Document) -> Result<(), Problem> {
        if self.groups.is_empty() {
            return Ok(());
        }
        let _shared = SharedSteps::enter(Budget::DEFAULT_STEPS);
        // What each instance takes is read whole before any of it is written: a formula that names a part finds it by the link that the part still has.
        let mut written: BTreeMap<u32, Vec<(SheetRef, CellAddr)>> = BTreeMap::new();
        for group in &self.groups {
            let Some(Owner::Page(page)) = group.first().map(|at| at.owner) else { continue };
            written.entry(page).or_default().extend(unlink_listed(doc, page, group, None)?);
        }
        for (page, cells) in written {
            drop_scale::recalculate(doc, page, cells)?;
        }
        // Last: the places of the other shapes hold until a marker leaves its list.
        let mut markers: BTreeMap<u32, Vec<Vec<u32>>> = BTreeMap::new();
        for at in &self.markers {
            if let Owner::Page(page) = at.owner {
                markers.entry(page).or_default().push(at.path.clone());
            }
        }
        for (page, places) in markers {
            drop_markers(doc, page, places);
        }
        Ok(())
    }

    /// Counts one shape of the master `master`, an instance or a member of one, and keeps its place while no cap is passed: in the list at `list`, that of the outermost instance it is in, which
    /// it begins when it is that instance. Another list may have been begun since, by an instance inside a shape of a master that stays.
    fn note(&mut self, (master, list): (u32, usize), instance: bool, at: ShapeRef, res: &Resolver<'_>, caps: &UpdateCaps) {
        if instance {
            let count = self.of_master.entry(master).or_default();
            *count = count.saturating_add(1);
            self.total = self.total.saturating_add(1);
        } else {
            self.members = self.members.saturating_add(1);
        }
        if self.past_cap.is_none() {
            self.work = self.work.saturating_add(unlink_work(res, &at));
        }
        if self.total > caps.instances || self.members > caps.member_changes || self.work > caps.member_changes.saturating_mul(WORK_PER_MEMBER) {
            self.past_cap.get_or_insert(master);
        }
        if self.past_cap.is_some() {
            return;
        }
        match self.groups.get_mut(list) {
            Some(group) => group.push(at),
            None => self.groups.push(vec![at]),
        }
    }
}

/// Calls `visit` with each shape of `list` that is inside no deleted one, in document order, with its path from the list: a deleted shape is visited,
/// and what is inside it is not. It reads at most [`MAX_SCANNED_SHAPES`] shapes, no deeper than a shape may be.
pub(crate) fn each_shape(list: &ShapeList, mut visit: impl FnMut(&Shape, &[u32])) {
    let mut path: Vec<u32> = Vec::new();
    // The level of the deleted shape whose members are being passed over.
    let mut deleted: Option<usize> = None;
    for (shape, depth) in list.walk().to_depth(MAX_SHAPE_DEPTH).take(MAX_SCANNED_SHAPES) {
        path.truncate(depth.saturating_add(1));
        match path.get_mut(depth) {
            Some(at) => *at = at.saturating_add(1),
            None => path.push(0),
        }
        if deleted.is_some_and(|level| depth > level) {
            continue;
        }
        deleted = shape.del.then_some(depth);
        visit(shape, &path);
    }
}
