//! What the members of a group give it: the paths it is met by and the labels it is met at. **Made when a click comes to the group** (`take.rs`), from the members read for the pointer, or from a
//! read of its own for a group whose members are not offered. The members are read here too.

use std::collections::HashMap;

use diacraft_engine::doc::{Shape, ShapeType};
use diacraft_engine::draw::Pose;

use super::item::box_of;
use super::items::is_drawn;
use super::{Item, Kind, MAX_GROUP_DEPTH, MAX_GROUP_VISITS, MAX_MEMBERS, Place, Reach, Reading, add_blocks, read_item};
use crate::edit::geom::P;

/// How many points of a member read for its group alone take one more of the group's visits.
const POINTS_PER_VISIT: usize = 64;

/// What the members of a group give it.
#[derive(Clone, Debug, Default)]
pub(super) struct Below {
    pub(super) paths: Vec<Reach>,
    pub(super) blocks: Vec<[P; 4]>,
    /// The box of `paths`, for a group the pointer has asked (`take.rs`).
    pub(super) extent: Option<(P, P)>,
    /// Whether some of the members were not read, so that the group is met by its box as well.
    pub(super) cut: bool,
}

impl Below {
    /// Whether `p` is in the box of the paths, with `tol` inches of reach.
    pub(super) fn holds(&self, p: P, tol: f64) -> bool {
        self.extent.is_some_and(|(lo, hi)| p.0 >= lo.0 - tol && p.0 <= hi.0 + tol && p.1 >= lo.1 - tol && p.1 <= hi.1 + tol)
    }

    /// What the group whose box is `corners`, and whose members gave this, is met by: its box too where some were not read.
    pub(super) fn close(mut self, corners: &[P; 4]) -> Below {
        if self.cut {
            self.paths.push(box_of(corners));
            self.cut = false;
        }
        self
    }

    /// Adds what the members of a member that a click may not pick give, and nothing of the member itself.
    fn pass(&mut self, inside: Below) {
        add_blocks(&mut self.blocks, inside.blocks);
        self.paths.extend(inside.paths);
    }

    /// Adds what the member `item`, whose own members gave `inside`, gives the groups round it.
    fn take(&mut self, item: &Item, inside: Below) {
        let inside = inside.close(&item.corners);
        add_blocks(&mut self.blocks, item.text_blocks.iter().copied().chain(inside.blocks));
        self.paths.extend(item.reaches(&inside.paths));
    }
}

/// Reads the members of `group` (at `path`, with its own pose first among `groups`) and, below them, the members of the groups among them, into
/// `out`. Stops at [`MAX_GROUP_DEPTH`] levels and when [`MAX_MEMBERS`] have been read. **Gives the text blocks of the members at every depth**; each member that is a group holds those below it.
/// `inner` takes, by its `ID`, what a group whose members are not offered gets from them (`below.rs`), and which groups were not read to their end.
pub(super) fn read_members(
    reading: &Reading<'_>,
    group: &Shape,
    path: &[u32],
    groups: &[Pose],
    out: &mut Vec<Item>,
    inner: &mut HashMap<u32, Below>,
) -> Vec<[P; 4]> {
    let mut blocks = Vec::new();
    if groups.len() > MAX_GROUP_DEPTH {
        if !group.children.is_empty() {
            inner.entry(group.id).or_default().cut = true;
        }
        return blocks;
    }
    for (index, child) in group.children.iter().enumerate() {
        if out.len() >= MAX_MEMBERS {
            inner.entry(group.id).or_default().cut = true;
            return blocks;
        }
        let Ok(at) = u32::try_from(index) else { continue };
        let mut child_path = path.to_vec();
        child_path.push(at);
        let place = Place { path: child_path.clone(), groups, parent: Some(group.id) };
        let Some((item, pose)) = read_item(reading, &place, child) else { continue };
        // A group set to group only has no members to offer, and none of the groups inside it either (every ancestor counts).
        // A tile reads the members of a line with two ends that is a group too.
        let is_group = item.kind == Kind::Group || (reading.all_members && item.is_group);
        let one_dimensional_group = !is_group && item.is_group;
        let has_members = is_group && (item.select_mode != 0 || reading.all_members);
        add_blocks(&mut blocks, item.text_blocks.iter().copied());
        let slot = out.len();
        out.push(item);
        if is_group {
            let mut poses = vec![pose];
            poses.extend_from_slice(groups);
            let below = if has_members {
                read_members(reading, child, &child_path, &poses, out, inner)
            } else {
                let walked = walk(reading, child, &child_path, &poses, &|_| true);
                let labels = walked.blocks.clone();
                inner.insert(child.id, walked);
                labels
            };
            add_blocks(&mut blocks, below.iter().copied());
            if let Some(member) = out.get_mut(slot) {
                add_blocks(&mut member.text_blocks, below);
            }
        } else if one_dimensional_group {
            // It offers no member, and is met where its members are.
            let mut poses = vec![pose];
            poses.extend_from_slice(groups);
            inner.insert(child.id, walk(reading, child, &child_path, &poses, &|_| true));
        }
    }
    blocks
}

/// What the members read of a group (`members`: every depth, in the group's order) give the group `id`, with what `inner` holds of the groups below that offer none. A member that `may_pick`
/// says no to (one on a hidden or a locked layer) gives nothing of its own.
pub(super) fn gather(members: &[Item], inner: &HashMap<u32, Below>, id: u32, may_pick: &dyn Fn(u32) -> bool) -> Below {
    let mut children: HashMap<u32, Vec<&Item>> = HashMap::new();
    for member in members {
        if let Some(parent) = member.parent {
            children.entry(parent).or_default().push(member);
        }
    }
    gather_in(&children, inner, id, 0, may_pick)
}

/// What the shapes below `group` (at `path`, with its own pose first among `groups`) give it, at every depth, **read for the group alone**: a group whose members are not offered to the pointer
/// (`SelectMode` 0, here or above) is met at its members all the same. At most [`MAX_GROUP_VISITS`] shapes are looked into, and the page's shares are as they were after.
pub(super) fn walk(reading: &Reading<'_>, group: &Shape, path: &[u32], groups: &[Pose], may_pick: &dyn Fn(u32) -> bool) -> Below {
    let shared = reading.shared;
    let held = (shared.visits.get(), shared.polylines.vertices.get(), shared.polylines.bytes.get());
    shared.visits.set(MAX_GROUP_VISITS);
    let below = walk_into(reading, group, path, groups, may_pick);
    shared.visits.set(held.0);
    shared.polylines.vertices.set(held.1);
    shared.polylines.bytes.set(held.2);
    below
}

fn gather_in(children: &HashMap<u32, Vec<&Item>>, inner: &HashMap<u32, Below>, id: u32, depth: usize, may_pick: &dyn Fn(u32) -> bool) -> Below {
    let mut below = inner.get(&id).cloned().unwrap_or_default();
    // A chain of groups is as long as they nest, which the scene read to at most MAX_GROUP_DEPTH levels; a hostile file may give a member the `ID` of its group.
    if depth > MAX_GROUP_DEPTH {
        return below;
    }
    for member in children.get(&id).into_iter().flatten() {
        let inside = if member.is_group { gather_in(children, inner, member.id, depth.saturating_add(1), may_pick) } else { Below::default() };
        if may_pick(member.id) {
            below.take(member, inside);
        } else {
            below.pass(inside);
        }
    }
    below
}

fn walk_into(reading: &Reading<'_>, group: &Shape, path: &[u32], groups: &[Pose], may_pick: &dyn Fn(u32) -> bool) -> Below {
    let mut below = Below::default();
    if groups.len() > MAX_GROUP_DEPTH {
        below.cut = !group.children.is_empty();
        return below;
    }
    for (index, child) in group.children.iter().enumerate() {
        let visits = reading.shared.visits.get();
        if visits == 0 {
            below.cut = true;
            break;
        }
        reading.shared.visits.set(visits.saturating_sub(1));
        let Ok(at) = u32::try_from(index) else { continue };
        if !is_drawn(child) {
            continue;
        }
        let mut child_path = path.to_vec();
        child_path.push(at);
        let place = Place { path: child_path.clone(), groups, parent: Some(group.id) };
        let Some((item, pose)) = read_item(reading, &place, child) else { continue };
        let points: usize = item.outline.iter().map(Vec::len).sum();
        reading.shared.visits.set(reading.shared.visits.get().saturating_sub(points / POINTS_PER_VISIT));
        let inside = if child.kind == ShapeType::Group {
            let mut inner = vec![pose];
            inner.extend_from_slice(groups);
            walk_into(reading, child, &child_path, &inner, may_pick)
        } else {
            Below::default()
        };
        if may_pick(item.id) {
            below.take(&item, inside);
        } else {
            below.pass(inside);
        }
    }
    below
}
