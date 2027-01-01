//! Add to Group and Remove from Group (which shapes are named; what the group becomes is ours, after a change
//!
//! The rules are in `docs/commands/shapes.md`, "Add to Group and Remove from Group": added shapes become the group's front members, as an operation's
//! result does (`shape-operations.md` SHAPEOPS-GROUP); a removed member goes one level up, just above its group, its size and pin tied to the group
//! it is in then; a group that loses its last member is deleted in the same step, as an Ungroup takes it away (`release_groups`); and
//! the group's frame is fitted afterwards. The locks are asked by the commands before this, except for a group with a member on a
//! locked layer, which is asked here. The members of a group are listed for a program by [`list`].

mod list;

pub use list::Member;

pub(crate) use list::direct_members;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};

use crate::draw::Problem;
use crate::draw::arrange::{put_siblings, siblings};
use crate::draw::container::regroup::{self, Left, Regroup};
use crate::draw::group::from_master::{TakeApart, free_part, refuse_linked};
use crate::draw::group::{MAX_GROUP_DEPTH, glued_ends, levels, release_groups, reparent_changes, unglued_cells};
use crate::draw::jumps::refresh_regrouped;
use crate::draw::lift::{Affine, Lift, lift};
use crate::draw::local::localise_geometry;
use crate::draw::member_flag;
use crate::draw::nested::{tie_to_group, untie};
use crate::draw::read::Reader;
use crate::draw::refit::MAX_REFIT_MEMBERS;
use crate::draw::scan;
use crate::draw::settle::settle_carried;
use crate::draw::shapes::deleted_part::{leave_markers, parts_at};

/// What the shapes that leave a group are said to be in a refusal.
const WHAT: &str = "removed from the group";

// ---- add ---------------------------------------------------------------------------------------------------------------------------

/// What Add to Group has found and checked before it writes anything: the group's place, the outermost of the shapes named with theirs, the list the group is in and the map that
/// carries a shape into the group's frame.
struct Checked {
    group_at: ShapeRef,
    shapes: Vec<(u32, ShapeRef)>,
    parent: Vec<u32>,
    into: Affine,
    regroup: Regroup,
}

// ---- remove ------------------------------------------------------------------------------------------------------------------------

/// A group that members are taken out of: its `ID`, how many of its members go, and whether they are all it has (then it goes too).
struct From {
    id: u32,
    going: usize,
    empties: bool,
}

/// What releasing the groups that lose every member and lifting the shapes from them did.
struct Released {
    /// The `ID`s of the groups that go with their last members, in the order of the drawing.
    ids_of_groups: Vec<u32>,
    /// The same groups, as a set.
    going_groups: BTreeSet<u32>,
    /// The `ID`s of the connectors that were glued to a group that goes.
    unglued: Vec<u32>,
    /// For each lifted shape, the names of the cells written.
    written: Vec<Vec<&'static str>>,
}

/// What `shape.remove_from_group` did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Removed {
    /// The `ID`s of the shapes taken out, in drawing order.
    pub ids: Vec<u32>,
    /// The `ID`s of the groups that went with their last members, in the order of the drawing.
    pub groups: Vec<u32>,
}

/// A shape that holds members.
pub(crate) fn is_group(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group || !shape.children.is_empty()
}

/// The path of the shape that holds the list a shape at `path` is in: empty for the page's list.
fn up(path: &[u32]) -> &[u32] {
    path.split_last().map_or(&[], |(_, up)| up)
}

/// The place of a shape at `path` in its list.
fn place(path: &[u32]) -> usize {
    path.last().and_then(|i| usize::try_from(*i).ok()).unwrap_or(usize::MAX)
}

fn step(n: usize) -> Result<u32, Problem> {
    u32::try_from(n).map_err(|_| Problem::failed("too many shapes"))
}

fn gone() -> Problem {
    Problem::failed("the list of shapes went away")
}

/// Refuses the group at `at` if it is a container of a design, whose members draw it.
pub(super) fn refuse_design(doc: &Document, at: &ShapeRef) -> Result<(), Problem> {
    match doc.shape(at) {
        Some(group) if crate::draw::container::is_design_group(group) => Err(Problem::failed(format!(
            "shape {} is a container of a design, whose members draw it: they are not grouped, and shapes are not added to them or removed from them \
             (container.add_member puts a shape in what the container holds, and a shape moved out of its box leaves it)",
            group.id
        ))),
        _ => Ok(()),
    }
}

/// Refuses the shape `id` at `at` if it draws a part of a data graphic: it is drawn for its shape, and the graphic would lose it. `what` is what cannot be done with it.
pub(super) fn refuse_graphic_member(doc: &Document, id: u32, at: &ShapeRef, what: &str) -> Result<(), Problem> {
    if doc.shape(at).is_some_and(|shape| crate::draw::data_graphic::is_member(doc, shape)) {
        return Err(Problem::failed(format!(
            // i18n: what = grouped | removed from the group
            "shape {id} is part of a data graphic and cannot be {what}: take the data graphic off instead (No Data Graphic, data_graphic.remove)"
        )));
    }
    Ok(())
}

/// Finds the group and the shapes and refuses what Add to Group refuses, **before anything is written**: the shapes named must be in the group's own list, the group no container of a
/// design, none of it on a locked layer, and the nesting within the limit.
fn check(doc: &Document, page: u32, group: u32, ids: &[u32]) -> Result<Checked, Problem> {
    let (_, found) = scan::named(doc, page, &[group])?;
    let group_at = found.into_iter().next().map(|(_, at)| at).ok_or_else(|| Problem::bad(format!("page {page} has no shape {group}")))?;
    if ids.contains(&group) {
        return Err(Problem::bad(format!("shape {group} is not added to itself: name the group in `group` and the shapes to add in `ids`")));
    }
    if !doc.shape(&group_at).is_some_and(|shape| is_group(shape)) {
        return Err(Problem::bad(format!("shape {group} is not a group")));
    }
    let (_, shapes) = scan::named(doc, page, ids)?;
    let shapes = scan::outermost(shapes);
    let parent: Vec<u32> = up(&group_at.path).to_vec();
    for (id, at) in &shapes {
        if at.path.len() > group_at.path.len() && at.path.starts_with(&group_at.path) {
            return Err(Problem::bad(format!("shape {id} is in the group already")));
        }
        if up(&at.path) != parent.as_slice() {
            return Err(Problem::bad(format!(
                "shape {id} is not in the same list as the group: a shape is added to a group that is beside it, on the page or in the same group"
            )));
        }
    }
    // A container is added with what it holds.
    let shapes = regroup::with_held(doc, page, shapes, "added to the group")?;
    if shapes.iter().any(|(id, _)| *id == group) {
        return Err(Problem::bad(format!("group {group} is in a container among the shapes to add: a container is not put in what it holds")));
    }
    refuse_design(doc, &group_at)?;
    crate::draw::layers::refuse_locked_in_group(doc, page, &[group], "changed")?;
    // The members are one level below the group.
    let deepest = shapes.iter().filter_map(|(_, at)| doc.shape(at)).map(|shape| levels(shape)).max().unwrap_or(1);
    if group_at.path.len().saturating_add(deepest) > MAX_GROUP_DEPTH {
        return Err(Problem::failed(format!("shapes are nested too deeply to add to the group (at most {MAX_GROUP_DEPTH} levels)")));
    }
    let into = Affine::of_pose(&Reader::new(doc).pose(&SheetRef::Shape(group_at.clone()))).inverse();
    let regroup = Regroup::added(doc, page, &parent, &shapes, group)?;
    Ok(Checked { group_at, shapes, parent, into, regroup })
}

/// Whether Add to Group would put the shapes `ids` into the group `group` of page `page`: the refusal in its words, or `Ok`. Nothing is written.
pub(crate) fn check_add(doc: &Document, page: u32, group: u32, ids: &[u32]) -> Result<(), Problem> {
    check(doc, page, group, ids).map(|_| ())
}

/// Puts the shapes `ids` into the group `group` of page `page`. → their `ID`s in drawing order, which is the order they have among the group's members.
pub fn add_to_group(doc: &mut Document, page: u32, group: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let Checked { group_at, shapes, parent, into, regroup } = check(doc, page, group, ids)?;
    let before = doc.clone();
    // A guide put in a group is in the group's frame: what is held to it is released first, as `shape.group` does.
    let guides: HashSet<u32> = shapes.iter().filter(|(_, at)| doc.shape(at).is_some_and(|s| s.kind == ShapeType::Guide)).map(|(id, _)| *id).collect();
    crate::snap::hold::release_holders(doc, page, &guides, &HashSet::new())?;
    crate::snap::hold::free_held_ends(doc, page, &shapes)?;
    let added: HashSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    regroup::part(doc, page, &parent, &added)?;
    let items: Vec<Lift> = shapes.iter().map(|(id, at)| Lift { id: *id, at: at.clone(), by: into }).collect();
    let written = lift(doc, &items, &glued_ends(doc, page, &added))?;
    // A part of a master's shape that goes into the group is no more a member of its instance, which would be given it again.
    let parts = parts_at(doc, page, shapes.iter().map(|(_, at)| at.path.as_slice()));
    // The members first, while the group's path holds; then the list the shapes leave.
    let list = siblings(doc, page, &parent).ok_or_else(gone)?;
    let picked: HashSet<usize> = shapes.iter().map(|(_, at)| place(&at.path)).collect();
    let mut members = siblings(doc, page, &group_at.path).ok_or_else(gone)?;
    let had = members.len();
    members.extend(list.iter().enumerate().filter(|(i, _)| picked.contains(i)).map(|(_, shape)| Arc::clone(shape)));
    put_siblings(doc, page, &group_at.path, ShapeList::from_vec(members))?;
    let rest: Vec<Arc<Shape>> =
        siblings(doc, page, &parent).ok_or_else(gone)?.into_iter().enumerate().filter(|(i, _)| !picked.contains(i)).map(|(_, shape)| shape).collect();
    put_siblings(doc, page, &parent, ShapeList::from_vec(rest))?;
    leave_markers(doc, page, &parent, parts.into_iter().flatten())?;
    // The group moved up its list by the shapes that left from below it.
    let was = place(&group_at.path);
    let mut path = parent.clone();
    path.push(step(was.saturating_sub(picked.iter().filter(|i| **i < was).count()))?);
    let group_ref = ShapeRef { owner: Owner::Page(page), path };
    let mut moved: Vec<(u32, ShapeRef)> = Vec::with_capacity(shapes.len());
    for (k, (id, _)) in shapes.iter().enumerate() {
        moved.push((*id, group_ref.child(step(had.saturating_add(k))?)));
    }
    // As for the members `shape.group` makes: an instance carries its master's geometry, and every member holds its size and pin as formulas of the group.
    let places: Vec<ShapeRef> = moved.iter().map(|(_, at)| at.clone()).collect();
    localise_geometry(doc, page, &places)?;
    let came_from = ShapeRef { owner: Owner::Page(page), path: parent.clone() };
    let old_parent = if parent.is_empty() { None } else { doc.shape(&came_from).map(|shape| shape.id) };
    tie_to_group(doc, group, &group_ref, &places, old_parent)?;
    // The members it had may hold numbers, as an older drawing's do: the group is one whose members follow it.
    let held = own_members(doc, &group_ref, had);
    tie_to_group(doc, group, &group_ref, &held, None)?;
    member_flag::mark_groups_of(doc, &places)?;
    let changed = reparent_changes(doc, &moved, &written);
    settle_carried(doc, Some(&before), page, &Changes { cells: changed, ..Changes::default() })?;
    regroup.fit(doc, page)?;
    let ids: Vec<u32> = moved.into_iter().map(|(id, _)| id).collect();
    refresh_regrouped(doc, page, &ids)?;
    Ok(ids)
}

/// The first `count` members of the group at `group` that are shapes of their own: a part of a master's shape takes its place from the master. None of a group of more members than an edit
/// reads for its frame ([`MAX_REFIT_MEMBERS`]), which keeps what it holds.
fn own_members(doc: &Document, group: &ShapeRef, count: usize) -> Vec<ShapeRef> {
    let Some(shape) = doc.shape(group).filter(|_| count <= MAX_REFIT_MEMBERS) else { return Vec::new() };
    (0_u32..)
        .zip(shape.children.iter().take(count))
        .filter(|(_, member)| !member.del && (member.master.is_some() || member.master_shape.is_none()))
        .map(|(place, _)| group.child(place))
        .collect()
}

// ---- join ----------------------------------------------------------------------------------------------------------------------------

/// Moves the shapes `ids` of the page's own list, made at places told in the frame of the group the shape `beside` is a member of, to the front of that group's members, as they are:
/// what a build makes beside a shape of a group joins it there, its size and pin tied to the group as `beside`'s are. Nothing is done when `beside` is on the page's own list.
pub(crate) fn join_beside(doc: &mut Document, page: u32, beside: u32, ids: &[u32]) -> Result<(), Problem> {
    let (_, found) = scan::named(doc, page, &[beside])?;
    let Some((_, at)) = found.into_iter().next() else { return Ok(()) };
    let holder = up(&at.path).to_vec();
    let Some((&top, _)) = holder.split_first() else { return Ok(()) };
    let owner = Owner::Page(page);
    let group = doc.shape(&ShapeRef { owner, path: holder.clone() }).map(|shape| shape.id).ok_or_else(gone)?;
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let tops = siblings(doc, page, &[]).ok_or_else(gone)?;
    let moving: Vec<_> = tops.into_iter().enumerate().filter(|(_, shape)| wanted.contains(&shape.id)).collect();
    if moving.is_empty() {
        return Ok(());
    }
    let before = doc.clone();
    // The members first, while the group's path holds; then the list the shapes leave.
    let mut members = siblings(doc, page, &holder).ok_or_else(gone)?;
    let had = members.len();
    let joined: Vec<u32> = moving.iter().map(|(_, shape)| shape.id).collect();
    let below = moving.iter().filter(|(i, _)| *i < usize::try_from(top).unwrap_or(usize::MAX)).count();
    members.extend(moving.into_iter().map(|(_, shape)| shape));
    put_siblings(doc, page, &holder, ShapeList::from_vec(members))?;
    // The page's list is read again: its copy of the group is the one that holds the new members now.
    let mut rest = siblings(doc, page, &[]).ok_or_else(gone)?;
    rest.retain(|shape| !wanted.contains(&shape.id));
    put_siblings(doc, page, &[], ShapeList::from_vec(rest))?;
    // The group moved up its list by the shapes that left from below its outermost holder.
    let mut path = holder;
    if let Some(first) = path.first_mut() {
        *first = first.saturating_sub(step(below)?);
    }
    let group_ref = ShapeRef { owner, path };
    let mut moved: Vec<(u32, ShapeRef)> = Vec::with_capacity(joined.len());
    for (k, id) in joined.into_iter().enumerate() {
        moved.push((id, group_ref.child(step(had.saturating_add(k))?)));
    }
    let mut places: Vec<ShapeRef> = moved.iter().map(|(_, at)| at.clone()).collect();
    localise_geometry(doc, page, &places)?;
    // `beside` is made a member's size and pin again too: a build writes them as numbers.
    places.push(group_ref.child(step(place(&at.path))?));
    tie_to_group(doc, group, &group_ref, &places, None)?;
    member_flag::mark_groups_of(doc, &places)?;
    let changed = reparent_changes(doc, &moved, &vec![Vec::new(); moved.len()]);
    settle_carried(doc, Some(&before), page, &Changes { cells: changed, ..Changes::default() })
}

// ---- take out ------------------------------------------------------------------------------------------------------------------------

/// Takes the shapes `ids` of page `page` out of the groups they are members of. A group that loses all its members goes in the same step, as an
/// Ungroup takes it away. A container goes with what it holds.
pub fn remove_from_group(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Removed, Problem> {
    let (removed, _) = take_out(doc, page, ids, TakeApart::RemoveFromGroup)?;
    refresh_regrouped(doc, page, &removed.ids)?;
    Ok(removed)
}

/// The shapes `ids` of `page` that leave their groups, with what the containers among them hold.
pub(super) fn leaving_with(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let (_, shapes) = scan::named(doc, page, ids)?;
    Ok(scan::outermost(regroup::with_held(doc, page, scan::outermost(shapes), WHAT)?))
}

/// [`remove_from_group`] for the command `what` → what it did, and where each shape taken out is now.
pub(super) fn take_out(doc: &mut Document, page: u32, ids: &[u32], what: TakeApart) -> Result<(Removed, Vec<(u32, ShapeRef)>), Problem> {
    if ids.is_empty() {
        return Ok((Removed::default(), Vec::new()));
    }
    let shapes = leaving_with(doc, page, ids)?;
    let mut groups = groups_left_by(doc, page, &shapes)?;
    // A part that Group takes out of a shape made from a master leaves the shape its master: a marker holds its place, and the group it left does not go with it.
    if what == TakeApart::GroupOne && free_part(doc, page, &shapes)? {
        groups.values_mut().for_each(|from| from.empties = false);
    }
    let owner = Owner::Page(page);
    let places: Vec<ShapeRef> = groups.keys().map(|path| ShapeRef { owner, path: path.clone() }).collect();
    let mut leaving: HashMap<&[u32], Vec<u32>> = HashMap::with_capacity(groups.len());
    for (id, at) in &shapes {
        leaving.entry(up(&at.path)).or_default().push(*id);
    }
    let left: Vec<Left<'_>> = groups
        .values()
        .zip(&places)
        .map(|(from, at)| Left {
            id: from.id,
            at,
            leaving: leaving.remove(at.path.as_slice()).unwrap_or_default(),
            goes: from.empties,
            members_before: false,
        })
        .collect();
    let regroup = Regroup::left(doc, page, &left, WHAT)?;
    // A part of a shape of a stencil takes its cells from the master until the link of the shape is broken.
    refuse_linked(doc, &shapes, what)?;
    let before = doc.clone();
    for group in left.iter().filter(|group| !group.goes) {
        regroup::part(doc, page, &group.at.path, &group.leaving.iter().copied().collect())?;
    }
    let items = lifts_from_group_poses(doc, &shapes);
    untie_group_sizes(doc, &shapes, &groups)?;
    let Released { ids_of_groups, going_groups, unglued, written } = release_and_lift(doc, page, &shapes, &groups, &items)?;
    let carried = carried_shapes(doc, &shapes)?;
    let moved = move_to_parent_lists(doc, page, &groups, &shapes, &carried)?;
    tie_to_parent_groups(doc, page, &moved)?;
    // Each list the groups were in, as its place was and as it is.
    let lists: HashMap<&[u32], &[u32]> = shapes.iter().zip(&moved).map(|((_, was), (_, now))| (up(up(&was.path)), up(&now.path))).collect();
    regroup.seat(doc, page, |was| lists.get(was).map_or_else(Vec::new, |now| now.to_vec()))?;
    let changed = reparent_changes(doc, &moved, &written).into_iter().chain(unglued_cells(doc, page, &unglued)?).collect();
    settle_carried(doc, Some(&before), page, &Changes { cells: changed, removed: going_groups.iter().copied().collect(), ..Changes::default() })?;
    Ok((Removed { ids: moved.iter().map(|(id, _)| *id).collect(), groups: ids_of_groups }, moved))
}

/// The groups they leave, by path.
fn groups_left_by(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<BTreeMap<Vec<u32>, From>, Problem> {
    let mut groups: BTreeMap<Vec<u32>, From> = BTreeMap::new();
    for (id, at) in shapes {
        if at.path.len() < 2 {
            return Err(Problem::bad(format!("shape {id} is not in a group")));
        }
        refuse_graphic_member(doc, *id, at, "removed from the group")?;
        let path = up(&at.path);
        let group = ShapeRef { owner: at.owner, path: path.to_vec() };
        let id = doc.shape(&group).map_or(0, |s| s.id);
        let from = groups.entry(path.to_vec()).or_insert_with(|| From { id, going: 0, empties: false });
        from.going = from.going.saturating_add(1);
    }
    for (path, from) in &mut groups {
        let group = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        refuse_design(doc, &group)?;
        from.empties = doc.shape(&group).is_some_and(|g| g.children.len() <= from.going);
    }
    let named: Vec<u32> = groups.values().map(|from| from.id).collect();
    crate::draw::layers::refuse_locked_in_group(doc, page, &named, "changed")?;
    // A group on a locked layer does not go with its last member.
    let emptied: Vec<u32> = groups.values().filter(|from| from.empties).map(|from| from.id).collect();
    crate::draw::layers::refuse_locked_emptying(doc, page, &emptied)?;
    Ok(groups)
}

/// Each shape is carried by the pose of the group it leaves, read before anything is written.
fn lifts_from_group_poses(doc: &Document, shapes: &[(u32, ShapeRef)]) -> Vec<Lift> {
    let reader = Reader::new(doc);
    shapes
        .iter()
        .map(|(id, at)| {
            let group = ShapeRef { owner: at.owner, path: up(&at.path).to_vec() };
            Lift { id: *id, at: at.clone(), by: Affine::of_pose(&reader.pose(&SheetRef::Shape(group))) }
        })
        .collect()
}

/// The formulas of the group's size go first: the lift leaves a width and a height as they are, and they would go on following a group the shape is not in.
fn untie_group_sizes(doc: &mut Document, shapes: &[(u32, ShapeRef)], groups: &BTreeMap<Vec<u32>, From>) -> Result<(), Problem> {
    let mut leaving: HashMap<u32, Vec<ShapeRef>> = HashMap::new();
    for (_, at) in shapes {
        let from = groups.get(up(&at.path)).map_or(0, |from| from.id);
        leaving.entry(from).or_default().push(at.clone());
    }
    for (from, members) in &leaving {
        untie(doc, *from, members)?;
    }
    Ok(())
}

/// A group that loses every member goes with the last, as an Ungroup takes a group away: the formulas that name it, the glue to it and the rows that name it, before the lift.
fn release_and_lift(
    doc: &mut Document,
    page: u32,
    shapes: &[(u32, ShapeRef)],
    groups: &BTreeMap<Vec<u32>, From>,
    items: &[Lift],
) -> Result<Released, Problem> {
    let ids_of_groups: Vec<u32> = groups.values().filter(|from| from.empties).map(|from| from.id).collect();
    let going_groups: BTreeSet<u32> = ids_of_groups.iter().copied().collect();
    let unglued = if going_groups.is_empty() { Vec::new() } else { release_groups(doc, page, items, &going_groups)? };
    let going: HashSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let written = lift(doc, items, &glued_ends(doc, page, &going))?;
    Ok(Released { ids_of_groups, going_groups, unglued, written })
}

/// The shapes themselves, as they are now that their cells are carried: what is found again once the lists are made again.
fn carried_shapes(doc: &Document, shapes: &[(u32, ShapeRef)]) -> Result<Vec<Arc<Shape>>, Problem> {
    shapes.iter().map(|(_, at)| doc.shape(at).cloned().ok_or_else(gone)).collect::<Result<_, _>>()
}

/// The latest and deepest lists first: a list is found by the places of the shapes above it, which a change before it would move. The members of a list that go are found by the
/// very shape and not by the place read before: a group inside gives its shapes to the list round it first, and the shapes after it there move on.
fn move_to_parent_lists(
    doc: &mut Document,
    page: u32,
    groups: &BTreeMap<Vec<u32>, From>,
    shapes: &[(u32, ShapeRef)],
    carried: &[Arc<Shape>],
) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let mut leaving: HashMap<&[u32], HashSet<*const Shape>> = HashMap::with_capacity(groups.len());
    for ((_, at), shape) in shapes.iter().zip(carried) {
        leaving.entry(up(&at.path)).or_default().insert(Arc::as_ptr(shape));
    }
    for (path, from) in groups.iter().rev() {
        let picked = leaving.get(path.as_slice()).ok_or_else(gone)?;
        let (taken, kept): (Vec<_>, Vec<_>) =
            siblings(doc, page, path).ok_or_else(gone)?.into_iter().partition(|shape| picked.contains(&Arc::as_ptr(shape)));
        let outer = up(path);
        if !from.empties {
            // The group keeps what is not taken. This comes first: the group is a shape of the list it stands in, which is read after.
            put_siblings(doc, page, path, ShapeList::from_vec(kept))?;
        }
        let mut list = siblings(doc, page, outer).ok_or_else(gone)?;
        if from.empties {
            // Nothing is left in it: the members stand in the group's place, in their order, and the group is not put back.
            let at = place(path);
            if at >= list.len() {
                return Err(gone());
            }
            list.splice(at..=at, taken);
        } else {
            let above = place(path).saturating_add(1).min(list.len());
            list.splice(above..above, taken);
        }
        put_siblings(doc, page, outer, ShapeList::from_vec(list))?;
    }
    let now = places_of(doc, page, carried)?;
    let moved: Vec<(u32, ShapeRef)> = shapes.iter().map(|(id, _)| *id).zip(now).collect();
    Ok(moved)
}

/// A shape that is still in a group (one level up) is tied to that one.
fn tie_to_parent_groups(doc: &mut Document, page: u32, moved: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    let mut inside: BTreeMap<Vec<u32>, Vec<ShapeRef>> = BTreeMap::new();
    for (_, at) in moved {
        if at.path.len() > 1 {
            inside.entry(up(&at.path).to_vec()).or_default().push(at.clone());
        }
    }
    for (path, members) in &inside {
        let group = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        let Some(id) = doc.shape(&group).map(|s| s.id) else { continue };
        tie_to_group(doc, id, &group, members, None)?;
    }
    Ok(())
}

/// Where each shape of `wanted` is on the page now, in their order: found by the very shape (what its `Arc` points at) and not by its `ID`, which a page may hold
/// twice. One walk of the page, no deeper than the model allows.
fn places_of(doc: &Document, page: u32, wanted: &[Arc<Shape>]) -> Result<Vec<ShapeRef>, Problem> {
    let at: HashMap<*const Shape, usize> = wanted.iter().enumerate().map(|(i, shape)| (Arc::as_ptr(shape), i)).collect();
    let mut found: Vec<Option<ShapeRef>> = vec![None; wanted.len()];
    let top = &doc.page(page).ok_or_else(gone)?.shapes;
    let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(top, Vec::new())];
    while let Some((list, base)) = stack.pop() {
        for (i, shape) in list.iter().enumerate() {
            let k = at.get(&Arc::as_ptr(shape)).copied();
            let deeper = base.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty();
            if k.is_none() && !deeper {
                continue;
            }
            let mut path = base.clone();
            path.push(step(i)?);
            if let Some(slot) = k.and_then(|k| found.get_mut(k)) {
                *slot = Some(ShapeRef { owner: Owner::Page(page), path: path.clone() });
            }
            if deeper {
                stack.push((&shape.children, path));
            }
        }
    }
    found.into_iter().map(|place| place.ok_or_else(|| Problem::failed("a shape taken out of a group went away"))).collect()
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/group/members/kani_proofs.rs"]
mod kani_proofs;
