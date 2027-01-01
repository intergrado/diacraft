//! How far the members of a group reach on the page, worked out once for a scene from what they draw: a click is looked for in a member wherever it stands.
//!
//! A member may stand far beyond its group's frame, as the swing of the classic chain-link gate does. The box of the group, its frame and its own paths, says nothing of it. The read ahead works the
//! reach out for every group of the page (`demand.rs`), and a click works it out for a group that it comes to first. **The walks of one scene share a room of their own**, which no walk gives back: a
//! page of many copies of a heavy group costs one room's worth and no more, and past it a group is looked for as far as half its longer side (`Item::may_reach`).

use diacraft_engine::doc::{Owner, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::draw::Pose;
use kurbo::Shape as _;

use super::below::POINTS_PER_VISIT;
use super::items::{Top, is_drawn};
use super::look::Look;
use super::paths::paths_of;
use super::read::read_pose;
use super::{Item, MAX_GROUP_DEPTH, MAX_GROUP_VISITS, Reading, Scene, Shared, inches, is_set, number};
use crate::edit::geom::{P, bounds_of, union};

/// The most shapes that the walks of one scene look into, all groups together: a shape of many points counts for more.
pub(super) const MAX_REACH_VISITS: usize = 200_000;
/// The most shapes that the walks of one question about a point look into: the groups past them are left to the read ahead. A walk that has begun goes to the end of its group.
pub(super) const MAX_CLICK_VISITS: usize = 200_000;

/// A walk of the shapes below a group for the box of what they draw.
struct Walk<'a> {
    /// The room that the walks of the scene share, which the geometry is read from.
    room: &'a Shared,
    /// The path to the shape being looked into.
    path: Vec<u32>,
    found: Option<(P, P)>,
    /// How many more shapes the walk may look into.
    visits: usize,
}

impl Scene {
    /// Whether a part of the shape `item` may be at `p`, with `tol` inches of reach: its box, and for a group all that its members draw, as far out as they stand.
    pub(super) fn may_reach(&self, item: &Item, p: P, tol: f64) -> bool {
        item.may_reach(p, tol) || (item.is_group && !item.hidden && self.members_reach(item).is_some_and(|reach| holds(reach, p, tol)))
    }

    /// Whether the reach of the group at place `top` of the page is still to be worked out.
    pub(super) fn wants_reach(&self, top: &Top) -> bool {
        top.read.get().is_some_and(|read| read.reach.get().is_none() && read.item.as_ref().is_some_and(|item| item.is_group))
    }

    /// Works out the reach of the group at place `at` of the page, which has been read, if it has not been.
    pub(super) fn reach_at(&self, reading: &Reading<'_>, at: usize) {
        if let Some(read) = self.items.tops().get(at).and_then(|top| top.read.get()) {
            read.reach.get_or_init(|| self.reach_of(reading, at));
        }
    }

    /// The box of all that the members of the group `item` draw: of a group of the page as [`Scene::reach_at`] has it, of a group in a group from the members read with it.
    fn members_reach(&self, item: &Item) -> Option<(P, P)> {
        if item.parent.is_some() {
            return self.below(item).and_then(|below| below.extent);
        }
        let at = self.home_of(item.id)?;
        let read = self.items.tops().get(at)?.read.get()?;
        if let Some(found) = read.reach.get() {
            return *found;
        }
        if self.click_visits.get() == 0 {
            return None;
        }
        let before = self.walk_room.visits.get();
        let found = *read.reach.get_or_init(|| self.reading(|reading| self.reach_of(reading, at)));
        self.click_visits.set(self.click_visits.get().saturating_sub(before.saturating_sub(self.walk_room.visits.get())));
        found
    }

    /// The box of all that the group at place `at` of the page holds draws: of its members as they were read, or, where they were not read to their end, of a walk that reads their geometry.
    fn reach_of(&self, reading: &Reading<'_>, at: usize) -> Option<(P, P)> {
        if let Some(group) = self.members.groups().get(at).and_then(|cell| cell.get())
            && !group.inner.values().any(|below| below.cut)
        {
            let members = group.members.iter().map(|member| member.bounds);
            let inner = group.inner.values().flat_map(|below| below.paths.iter()).filter_map(|reach| bounds_of(reach.points.iter()));
            return members.chain(inner).reduce(union);
        }
        let top = self.items.tops().get(at)?;
        let place = u32::try_from(at).ok()?;
        let path = self.among.path_to(place);
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(self.page), path: path.clone() });
        let poses = self.among.below(read_pose(reading.res, reading.worked, &sheet));
        let room = &self.walk_room;
        let given = room.visits.get().min(MAX_GROUP_VISITS);
        let mut walk = Walk { room, path, found: None, visits: given };
        walk_boxes(reading, &top.shape, &poses, &mut walk);
        // The walk takes from the room of the walks, not from that of the reads, and counts in a frame's share as the looks into members do.
        let looked = given.saturating_sub(walk.visits);
        room.visits.set(room.visits.get().saturating_sub(looked));
        reading.shared.asked.set(reading.shared.asked.get().saturating_add(looked));
        walk.found
    }
}

/// Adds to `walk` what the shapes below `group`, whose own pose is the first of `poses` (the innermost first), draw, at every depth.
fn walk_boxes(reading: &Reading<'_>, group: &Shape, poses: &[Pose], walk: &mut Walk<'_>) {
    if poses.len() > MAX_GROUP_DEPTH {
        return;
    }
    for (index, child) in group.children.iter().enumerate() {
        if walk.visits == 0 {
            return;
        }
        walk.visits -= 1;
        let Ok(at) = u32::try_from(index) else { continue };
        if !is_drawn(child) {
            continue;
        }
        walk.path.push(at);
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(reading.page), path: walk.path.clone() });
        let pose = read_pose(reading.res, reading.worked, &sheet);
        add_box(reading, &sheet, &pose, poses, walk);
        if child.kind == ShapeType::Group {
            let mut inner = vec![pose];
            inner.extend_from_slice(poses);
            walk_boxes(reading, child, &inner, walk);
        }
        walk.path.pop();
    }
}

/// Adds to `walk` the box of the frame, the geometry and the ends of the shape at `sheet`, whose pose is `pose` in the groups of `poses`.
fn add_box(reading: &Reading<'_>, sheet: &SheetRef, pose: &Pose, poses: &[Pose], walk: &mut Walk<'_>) {
    let n = |name: &str| number(reading.res, reading.worked, sheet, name);
    let lift = |p: P| poses.iter().fold(p, |q, group| group.up(q));
    let up = |p: P| inches(lift(pose.up(p)), reading.per_inch);
    let (width, height) = (n("Width"), n("Height"));
    let mut points: Vec<P> = [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].into_iter().map(up).collect();
    let geometry = paths_of(reading.res, reading.worked, sheet, (width, height), Look::PLACES, walk.room);
    points.extend(geometry.runs.iter().flat_map(|run| run.points.iter().copied()).map(up));
    for section in &geometry.curves {
        let bounds = section.stroke.bounding_box();
        points.extend([(bounds.x0, bounds.y0), (bounds.x1, bounds.y0), (bounds.x1, bounds.y1), (bounds.x0, bounds.y1)].into_iter().map(up));
    }
    if ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| is_set(reading.res, sheet, name)) {
        points.extend([(n("BeginX"), n("BeginY")), (n("EndX"), n("EndY"))].map(|p| inches(lift(p), reading.per_inch)));
    }
    walk.visits = walk.visits.saturating_sub(points.len() / POINTS_PER_VISIT);
    walk.found = walk.found.into_iter().chain(bounds_of(&points)).reduce(union);
}

/// Whether the box `(lo, hi)` holds `p`, with `tol` inches of reach.
fn holds((lo, hi): (P, P), p: P, tol: f64) -> bool {
    p.0 >= lo.0 - tol && p.0 <= hi.0 + tol && p.1 >= lo.1 - tol && p.1 <= hi.1 + tol
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/reach/tests.rs"]
mod tests;
