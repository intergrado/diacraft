//! Reading the shapes of a page when they are asked for, and ahead of that.
//!
//! A page of 5,000 BPMN Tasks holds some 65,000 shapes, members counted, and a read of one resolves dozens of cells: read at once they would hold a frame. So **a shape is read the
//! first time something asks for it**: by its `ID`, or because its circle ([`Near`](super::near::Near)) holds the point a click or a drag asks about; the members of a group when the group is
//! asked for them. **The window reads ahead, a share a frame, what is nearest the pointer first** ([`Scene::read_ahead`]), so that what no circle tells (the bend of a connector far from its
//! ends, a label far from its shape) is met too, and nothing waits when it is asked for.

use std::cell::{Cell, OnceCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_engine::doc::{Document, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::draw::worked::{Worked, WorkedBudget};

use super::among::Among;
use super::below::read_members;
use super::carry::Took;
use super::items::{Top, TopRead, is_drawn};
use super::members::Group;
use super::reach::MAX_CLICK_VISITS;
use super::read::read_pose;
use super::{
    EndsGlue, Item, Kind, MAX_GROUP_DEPTH, MAX_HELD_MEMBERS, MAX_HELD_POINTS, MAX_MEMBERS, Place, Reading, Scene, Shared, add_blocks, labels_below,
    read_item,
};
use crate::edit::geom::P;

/// The most shapes one question about a point reads, the front-most of those there: a page of thousands of shapes in one place is read a part at a time.
const MAX_NEAR: usize = 2_000;

/// The page a reading is of, its unit, whether every group's members are read, and the list the scene's own shapes are in.
pub(super) type View<'a> = (u32, f64, bool, &'a Among);

impl Scene {
    /// What a reading of the scene's page needs to know of it.
    pub(super) fn view(&self) -> View<'_> {
        (self.page, self.per_inch, self.stamp.all_members, &self.among)
    }

    pub(super) fn reading<T>(&self, work: impl FnOnce(&Reading<'_>) -> T) -> T {
        with_reading(&self.doc, &self.shared, &self.worked, self.view(), work)
    }

    /// The top-level shape at place `at` of the page, read now if it has not been. `None` for one that is not drawn.
    pub(super) fn item_at(&self, at: usize) -> Option<&Item> {
        let top = self.items.tops().get(at)?;
        if top.read.get().is_none() {
            self.reading(|reading| self.read_item_at(reading, at));
        }
        top.read.get()?.item.as_ref()
    }

    /// The members the top-level shape at place `at` offers the pointer, read now if they have not been: `None` for a shape that is no group or offers none.
    pub(super) fn group_at(&self, at: usize) -> Option<&Group> {
        self.item_at(at)?;
        self.asked.set(Some(at));
        let group = self.members.groups().get(at)?;
        if group.get().is_none() && self.items.tops().get(at).is_some_and(|top| self.offers_members(top)) {
            self.reading(|reading| self.read_members_at(reading, at, false));
        }
        group.get()
    }

    /// The place of the top-level shape that has the `ID`, or holds the member that has it.
    pub(super) fn home_of(&self, id: u32) -> Option<usize> {
        self.index.get(&id).or_else(|| self.homes.get_or_init(|| homes_of(self.items.tops())).get(&id)).copied()
    }

    /// The shape with this `ID`, read if it has not been, whether or not the pointer is offered it.
    pub(super) fn item_of(&self, id: u32) -> Option<&Item> {
        // A member whose `ID` a top-level shape has too is reached through the top-level one (a hostile file).
        if let Some(at) = self.index.get(&id) {
            return self.item_at(*at);
        }
        let group = self.group_at(self.home_of(id)?)?;
        group.members.get(*group.index.get(&id)?)
    }

    /// Whether the pointer is offered `item`: a top-level shape, or a member whose groups all take more than the group alone.
    pub(super) fn offers_pointer(&self, item: &Item) -> bool {
        if self.stamp.all_members {
            return true;
        }
        let mut at = item;
        // A chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
        for _ in 0..=MAX_GROUP_DEPTH + 1 {
            let Some(parent) = at.parent else { return true };
            let Some(group) = self.item_of(parent) else { return false };
            if group.select_mode == 0 {
                return false;
            }
            at = group;
        }
        false
    }

    /// What each end of the shape at place `at` is glued to: nothing for a second shape with the `ID` of another.
    pub(super) fn glue_at(&self, at: usize) -> EndsGlue {
        let id = self.items.tops().get(at).map(|top| top.shape.id).filter(|id| self.index.get(id) == Some(&at));
        id.and_then(|id| self.glue.get(&id)).copied().unwrap_or_default()
    }

    /// Reads the top-level shape at place `at`, if it has not been read.
    pub(super) fn read_item_at(&self, reading: &Reading<'_>, at: usize) {
        let (Some(top), Ok(place)) = (self.items.tops().get(at), u32::try_from(at)) else { return };
        top.read.get_or_init(|| {
            let mark = Took::begin(reading);
            let item = read_top(reading, &top.shape, place).map(|item| Item { glue: self.glue_at(at), ..item });
            let took = Took::since(reading, &mark, item.as_slice(), 0);
            self.shared.hold(&took);
            TopRead { item, took, reach: OnceCell::new() }
        });
    }

    /// Reads the members of the top-level shape at place `at`, which has been read, if it offers any and they have not been read. `for_targets` reads them too for a group that offers the pointer
    /// none, where its members are snap targets.
    pub(super) fn read_members_at(&self, reading: &Reading<'_>, at: usize, for_targets: bool) {
        let (Some(top), Some(group), Ok(place)) = (self.items.tops().get(at), self.members.groups().get(at), u32::try_from(at)) else { return };
        if !self.offers_members(top) && !(for_targets && self.target_members(top)) {
            return;
        }
        group.get_or_init(|| {
            let mark = Took::begin(reading);
            let (mut members, mut inner) = (Vec::new(), HashMap::new());
            let path = self.among.path_to(place);
            let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(self.page), path: path.clone() });
            read_members(
                reading,
                &top.shape,
                &path,
                &self.among.below(read_pose(reading.res, reading.worked, &sheet)),
                &mut members,
                &mut inner,
                &mut HashSet::from([top.shape.id]),
            );
            let took = Took::since(reading, &mark, &members, members.len());
            self.shared.hold(&took);
            // The first with an `ID` is the one found by it.
            let index = members.iter().enumerate().rev().map(|(place, member)| (member.id, place)).collect();
            Group { members, index, inner, took }
        });
    }

    /// Whether `top` is a group, as it was read, whose members are offered to the pointer. A tile reads the members of every group, a line with two ends that is one among them
    /// (a block arrow).
    fn offers_members(&self, top: &Top) -> bool {
        let item = top.read.get().and_then(|read| read.item.as_ref());
        item.is_some_and(|item| if self.stamp.all_members { item.is_group } else { item.kind == Kind::Group && item.select_mode != 0 })
    }

    /// Whether `top` is a group whose members are snap targets, whatever the pointer is offered.
    fn target_members(&self, top: &Top) -> bool {
        top.read.get().and_then(|read| read.item.as_ref()).is_some_and(|item| item.kind == Kind::Group && item.snap_members)
    }

    /// Whether the members of the shape at place `at`, which has been read, fit beside those read so far in the [`MAX_MEMBERS`] that are read with nothing asking for them.
    pub(super) fn has_room_for_members_of(&self, at: usize) -> bool {
        let Some(top) = self.items.tops().get(at) else { return false };
        !self.offers_members(top) || self.shared.members.get().saturating_add(count_below(&top.shape)) <= MAX_MEMBERS
    }

    /// Whether the group at place `at` holds more members than are read ahead in all: it is read when it is asked for, and not before.
    fn is_too_big_to_read_ahead(&self, at: usize) -> bool {
        self.items.tops().get(at).is_some_and(|top| count_below(&top.shape) > MAX_MEMBERS)
    }

    /// Reads the top-level shapes that may be within `reach` inches of `p` and have not been read, the front-most first.
    pub(super) fn read_near(&self, p: P, reach: f64) {
        let tops = self.items.tops().iter().enumerate().rev();
        let near: Vec<usize> =
            tops.filter(|(_, top)| top.read.get().is_none() && top.near.distance(p) <= reach).map(|(at, _)| at).take(MAX_NEAR).collect();
        if !near.is_empty() {
            self.reading(|reading| near.into_iter().for_each(|at| self.read_item_at(reading, at)));
        }
    }

    /// Whether `item`, or a text block of its own or its members', is within `reach` inches of `p` by its box, or a group by the reach of its members.
    fn is_near(&self, item: &Item, p: P, reach: f64) -> bool {
        let within = |(lo, hi): (P, P)| p.0 >= lo.0 - reach && p.0 <= hi.0 + reach && p.1 >= lo.1 - reach && p.1 <= hi.1 + reach;
        self.may_reach(item, p, reach) || item.text_blocks.iter().any(|block| crate::edit::geom::bounds_of(block).is_some_and(within))
    }

    /// The top-level shapes read, with every one that may be within `reach` inches of `p` among them, in the page's order.
    pub(crate) fn items_near(&self, p: P, reach: f64) -> impl DoubleEndedIterator<Item = &Item> {
        self.read_near(p, reach);
        self.items.iter()
    }

    /// The shapes a connector's end within `reach` inches of `p` may be glued to a point of, front to back, the top-level ones first: with every one that is near among them, and the members of the
    /// groups near that offer theirs as targets.
    pub(crate) fn targets_near(&self, p: P, reach: f64) -> impl Iterator<Item = &Item> {
        self.read_near(p, reach);
        self.click_visits.set(MAX_CLICK_VISITS);
        let holds = |top: &Top| {
            let item = top.read.get().and_then(|read| read.item.as_ref());
            item.is_some_and(|item| item.kind == Kind::Group && item.snap_members && self.is_near(item, p, reach))
        };
        let tops = self.items.tops().iter().zip(self.members.groups()).enumerate();
        let near: Vec<usize> = tops.filter(|(_, (top, group))| group.get().is_none() && holds(top)).map(|(at, _)| at).take(MAX_NEAR).collect();
        if !near.is_empty() {
            self.reading(|reading| near.into_iter().for_each(|at| self.read_members_at(reading, at, true)));
        }
        self.items.iter().rev().chain(self.members.iter().rev())
    }

    /// The pins of the top-level shapes that are drawn, in inches: a shape is read for it only where its pin has to be worked out.
    pub(crate) fn pins(&self) -> impl Iterator<Item = P> {
        let drawn = self.items.tops().iter().enumerate().filter(|(_, top)| is_drawn(&top.shape));
        drawn.filter_map(move |(at, top)| top.near.pin().or_else(|| self.item_at(at).map(|item| item.pin)))
    }

    /// The box round the scene's own shapes, in inches: the lower left corner and the upper right one. Every one of them is read for it. `None` when there is none to see.
    pub(crate) fn extent(&self) -> Option<(P, P)> {
        let every = (0..self.items.tops().len()).filter_map(|at| self.item_at(at)).map(|item| item.bounds);
        every.reduce(|(lo, hi), (low, high)| ((lo.0.min(low.0), lo.1.min(low.1)), (hi.0.max(high.0), hi.1.max(high.1))))
    }

    /// Reads on, ahead of what asks for it, for as long as `more` says so, which is told how many shapes this call has read or looked into: the top-level shapes nearest `focus` first, then the
    /// members of the groups nearest it, up to [`MAX_MEMBERS`], then how far the members of each group reach. → whether there is nothing left to read ahead. What the scene holds past its
    /// limits is let go first.
    pub(crate) fn read_ahead(&mut self, focus: P, more: &mut dyn FnMut(usize) -> bool) -> bool {
        self.let_go();
        self.whole = self.whole || self.read_on(focus, more);
        self.whole
    }

    /// Whether the scene has been read ahead to its end.
    pub(crate) fn is_whole(&self) -> bool {
        self.whole
    }

    fn read_on(&self, focus: P, more: &mut dyn FnMut(usize) -> bool) -> bool {
        let before = self.shared.asked.get();
        let mut goes_on = || more(self.shared.asked.get().saturating_sub(before));
        self.reading(|reading| {
            for at in self.nearest(focus, |_, top| top.read.get().is_none()) {
                if self.shared.points.get() >= MAX_HELD_POINTS {
                    return true;
                }
                if !goes_on() {
                    return false;
                }
                self.read_item_at(reading, at);
            }
            let groups = self.members.groups();
            for at in self.nearest(focus, |at, top| self.offers_members(top) && groups.get(at).is_some_and(|group| group.get().is_none())) {
                if self.is_too_big_to_read_ahead(at) {
                    continue;
                }
                if self.shared.points.get() >= MAX_HELD_POINTS || !self.has_room_for_members_of(at) {
                    break;
                }
                if !goes_on() {
                    return false;
                }
                self.read_members_at(reading, at, false);
            }
            for at in self.nearest(focus, |_, top| self.wants_reach(top)) {
                if !goes_on() {
                    return false;
                }
                self.reach_at(reading, at);
            }
            true
        })
    }

    /// The places of the top-level shapes `takes` says yes to, the nearest to `focus` first.
    fn nearest(&self, focus: P, takes: impl Fn(usize, &Top) -> bool) -> Vec<usize> {
        let tops = self.items.tops().iter().enumerate().filter(|(at, top)| takes(*at, top));
        let mut found: Vec<(f64, usize)> = tops.map(|(at, top)| (top.near.distance(focus), at)).collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        found.into_iter().map(|(_, at)| at).collect()
    }

    /// Lets go of what the scene holds past its limits: the members of the groups but those of the group asked for last (the pointer may be in a group of very many members, which would
    /// else be read again at every frame), and the top-level shapes too where the points of their outlines alone are past twice what is read ahead.
    fn let_go(&mut self) {
        let most_points = MAX_HELD_POINTS.saturating_mul(2);
        if self.shared.members.get() <= MAX_HELD_MEMBERS && self.shared.points.get() <= most_points {
            return;
        }
        let keep = self.asked.get();
        let mut dropped = false;
        for (at, cell) in self.members.groups_mut().iter_mut().enumerate() {
            if Some(at) != keep
                && let Some(group) = cell.get()
            {
                self.shared.let_go(&group.took);
                *cell = Rc::default();
                dropped = true;
            }
        }
        if dropped {
            self.belows.get_mut().clear();
        }
        if self.shared.points.get() > most_points {
            for top in self.items.tops_mut() {
                if let Some(read) = top.read.get() {
                    self.shared.let_go(&read.took);
                    top.read = Rc::default();
                }
            }
        }
    }
}

/// Runs `work` with a reading of page `view.0` of `doc`: one resolver and one evaluator for all it reads.
pub(super) fn with_reading<T>(doc: &Document, shared: &Shared, budget: &WorkedBudget, view: View<'_>, work: impl FnOnce(&Reading<'_>) -> T) -> T {
    let _scope = budget.enter();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let (page, per_inch, all_members, among) = view;
    work(&Reading { doc, res: &res, worked: &worked, page, per_inch, all_members, among, shared })
}

/// Reads the top-level shape `shape`, which is the shape at place `at` of its list: `None` for a shape that is not drawn. A group holds the text blocks of its members, at every depth, whether
/// or not the members are offered to the pointer.
fn read_top(reading: &Reading<'_>, shape: &Shape, at: u32) -> Option<Item> {
    let path = reading.among.path_to(at);
    let place = Place { path: path.clone(), groups: &reading.among.groups, parent: None };
    let (mut item, pose) = read_item(reading, &place, shape)?;
    if item.is_group {
        add_blocks(&mut item.text_blocks, labels_below(reading, shape, &path, &reading.among.below(pose)));
    }
    Some(item)
}

/// How many shapes there are below `shape`, to the depth the scene reads, counted no further than one past [`MAX_MEMBERS`].
fn count_below(shape: &Shape) -> usize {
    fn count(shape: &Shape, levels: usize, found: &Cell<usize>) {
        if levels == 0 {
            return;
        }
        for child in &shape.children {
            if found.get() > MAX_MEMBERS {
                return;
            }
            found.set(found.get() + 1);
            count(child, levels - 1, found);
        }
    }
    let found = Cell::new(0);
    count(shape, MAX_GROUP_DEPTH, &found);
    found.get()
}

/// The place of the top-level shape each member is in, by the member's `ID`, to the depth the scene reads: the first with an `ID` in the page's order.
fn homes_of(tops: &[Top]) -> HashMap<u32, usize> {
    fn note(shape: &Shape, levels: usize, at: usize, homes: &mut HashMap<u32, usize>) {
        if levels == 0 {
            return;
        }
        for child in shape.children.iter().filter(|child| is_drawn(child)) {
            homes.entry(child.id).or_insert(at);
            note(child, levels - 1, at, homes);
        }
    }
    let mut homes = HashMap::new();
    for (at, top) in tops.iter().enumerate().filter(|(_, top)| is_drawn(&top.shape)) {
        note(&top.shape, MAX_GROUP_DEPTH, at, &mut homes);
    }
    homes
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/demand/tests.rs"]
mod tests;
