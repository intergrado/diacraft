//! A grouped shape of a stencil taken apart (`docs/commands/shapes.md`): Ungroup, and Remove from Group, Group and Convert to Group on a part, first break the link of the whole
//! shape to its master, as its parts share it. The shape is then a group like any other, and the ways of today take it apart. The window asks a person before ([`question`]), and a program passes `break_master`.
//!
//! What the master gives is written onto the group and onto each of its parts, at every depth ([`super::local`]). A shape inside with a master of its own, as a person puts one there or a data
//! graphic has, keeps its own link.

mod linked;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, Document, Member, Owner, RowKey, Shape, ShapeRef, SheetRef};

use super::convert_group::convert_to_group;
use super::local::{MAX_LOCALISED_WORK, keep_names, unlink_listed};
use super::members::leaving_with;
use super::{group_shapes, split_apart, to_take, ungroup_shapes};
use crate::draw::change_ids::stem_of;
use crate::draw::lift::Affine;
use crate::draw::names::{numbered, set_name};
use crate::draw::read::Reader;
use crate::draw::refit::given;
use crate::draw::remap::{frozen, with_cells};
use crate::draw::scan;
use crate::draw::settle::settle_carried;
use crate::draw::shapes::deleted_part::{drop_markers, leave_markers, parts_at};
use crate::draw::worked::Worked;
use crate::draw::{Problem, protect, remove_from_group, shape_mut};
use crate::formatting::draws_own_figure;
use linked::Linked;

/// A command that takes a grouped shape of a stencil apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakeApart {
    Ungroup,
    RemoveFromGroup,
    /// Group on one part, which takes it out of its group first.
    GroupOne,
    /// Convert to Group on a part, which stays at its place.
    ConvertToGroup,
}

/// What a person is asked before a command breaks a link ([`question`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// The command breaks no link.
    None,
    /// It breaks one, and nothing else stands in its way.
    Ask,
    /// It would break one, and is refused for another reason: a call with `break_master` says it.
    Refused,
}

impl TakeApart {
    /// The words of a call that would break the link of the shape `name` and does not say `break_master`.
    pub(in crate::draw::group) fn refusal(self, name: &str) -> String {
        match self {
            TakeApart::Ungroup => {
                format!(
                    crate::said!("{name} was made from a master, and Ungroup breaks its link to the master: pass break_master true to do that"),
                    name = name
                )
            }
            TakeApart::RemoveFromGroup => format!(
                crate::said!("{name} was made from a master, and Remove from Group breaks its link to the master: pass break_master true to do that"),
                name = name
            ),
            TakeApart::GroupOne => format!(
                crate::said!("{name} was made from a master, and Group breaks its link to the master: pass break_master true to do that"),
                name = name
            ),
            TakeApart::ConvertToGroup => format!(
                crate::said!("{name} was made from a master, and Convert to Group breaks its link to the master: pass break_master true to do that"),
                name = name
            ),
        }
    }

    /// The shapes the command takes apart or takes out of their groups, of the shapes `ids` it names.
    fn shapes(self, doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
        match self {
            TakeApart::Ungroup => Ok(to_take(doc, page, ids)?.groups),
            TakeApart::RemoveFromGroup => leaving_with(doc, page, ids),
            TakeApart::GroupOne => {
                let named = scan::outermost(scan::named(doc, page, ids)?.1);
                let alone = named.len() == 1 && named.iter().all(|(_, at)| at.path.len() > 1);
                if alone { leaving_with(doc, page, ids) } else { Ok(Vec::new()) }
            }
            TakeApart::ConvertToGroup => Ok(scan::named(doc, page, ids)?.1),
        }
    }

    /// The shapes whose link the command breaks when it takes `shapes`, each once and in the order of the drawing.
    fn links(self, doc: &Document, shapes: &[(u32, ShapeRef)]) -> Vec<ShapeRef> {
        let breaks = |shape: &Shape| is_part(shape) || self == TakeApart::Ungroup && shape.master.is_some();
        let found = shapes.iter().filter(|(_, at)| doc.shape(at).is_some_and(|shape| breaks(shape))).map(|(_, at)| linked_by(doc, at));
        found.map(|at| (at.path.clone(), at)).collect::<BTreeMap<_, _>>().into_values().collect()
    }

    /// The command itself, on the shapes `ids` of `page`.
    fn run(self, doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
        match self {
            TakeApart::Ungroup => ungroup_shapes(doc, page, ids).map(|_| ()),
            TakeApart::RemoveFromGroup => remove_from_group(doc, page, ids).map(|_| ()),
            TakeApart::GroupOne => group_shapes(doc, page, ids, 0).map(|_| ()),
            TakeApart::ConvertToGroup => convert_to_group(doc, page, ids, 0, true).map(|_| ()),
        }
    }
}

/// Whether the shape stands for a shape of the master of the instance it is in, and takes its cells from it.
fn is_part(shape: &Shape) -> bool {
    shape.master.is_none() && shape.master_shape.is_some()
}

/// The shape whose link the shape at `at` has: the shape itself, or for a part the nearest shape round it that has a master.
fn linked_by(doc: &Document, at: &ShapeRef) -> ShapeRef {
    let is_instance = |at: &ShapeRef| doc.shape(at).is_some_and(|shape| shape.master.is_some());
    let mut up = (1..=at.path.len()).rev().filter_map(|length| Some(ShapeRef { owner: at.owner, path: at.path.get(..length)?.to_vec() }));
    up.find(is_instance).unwrap_or_else(|| at.clone())
}

/// The words that keep the shape at `at` whole: it is a container or a list, which is more than a group.
fn kept_whole(worked: &Worked<'_>, at: &ShapeRef) -> Option<String> {
    let id = worked.document().shape(at)?.id;
    let sheet = SheetRef::Shape(at.clone());
    let row = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    let kind = worked.resolver().resolve(&sheet, &row).and_then(|found| worked.text_of(&sheet, &row, &found))?;
    matches!(kind.trim(), "Container" | "List").then(|| {
        format!(
            crate::said!("shape {id} is a container or a list, and what it holds would be left with no holder: it is not taken apart; use Disband Container (container.disband) to take the frame away and keep what it holds"),
            id = id
        )
    })
}

/// [`kept_whole`] of the shape of a stencil that the member at `at` is a part of; `None` for a member that is no part of one.
pub(in crate::draw::group) fn part_kept_whole(worked: &Worked<'_>, at: &ShapeRef) -> Option<String> {
    let doc = worked.document();
    doc.shape(at).filter(|shape| is_part(shape)).and_then(|_| kept_whole(worked, &linked_by(doc, at)))
}

/// How long the path of the member at `at` is once Group has taken it out alone: it goes one level up, and a part of a shape made from a master goes beside that shape, out of
/// every group inside it.
pub(in crate::draw::group) fn depth_beside(doc: &Document, at: &ShapeRef) -> usize {
    match doc.shape(at) {
        Some(shape) if is_part(shape) => linked_by(doc, at).path.len(),
        _ => at.path.len().saturating_sub(1),
    }
}

/// Refuses in words a shape of `links` that is more than a group, when the command `what` leaves it one and takes the shapes `shapes`, and one of whose parts its master alone holds. An Ungroup of a
/// container itself leaves none.
fn check_links(doc: &Document, links: &[ShapeRef], shapes: &[(u32, ShapeRef)], what: TakeApart) -> Result<(), Problem> {
    let apart: HashSet<&[u32]> = if what == TakeApart::Ungroup { shapes.iter().map(|(_, at)| at.path.as_slice()).collect() } else { HashSet::new() };
    let worked = Worked::new(doc);
    let res = worked.resolver();
    for at in links {
        let id = doc.shape(at).map_or(0, |shape| shape.id);
        if !apart.contains(at.path.as_slice())
            && let Some(words) = kept_whole(&worked, at)
        {
            return Err(Problem::failed(words));
        }
        let left_out = |at: &ShapeRef| res.effective_members(at).is_some_and(|members| members.iter().any(|m| matches!(m, Member::Omitted(_))));
        if Linked::below(doc, at).places.iter().any(left_out) {
            return Err(Problem::failed(format!("shape {id} shows parts that only its master holds, and they would be lost: it is not taken apart")));
        }
    }
    Ok(())
}

/// Refuses in words the command `what` for the shapes `shapes` when it would break a link: every other refusal comes before.
pub(super) fn refuse_linked(doc: &Document, shapes: &[(u32, ShapeRef)], what: TakeApart) -> Result<(), Problem> {
    let links = what.links(doc, shapes);
    let Some(first) = links.first() else { return Ok(()) };
    check_links(doc, &links, shapes, what)?;
    let id = doc.shape(first).map_or(0, |shape| shape.id);
    Err(Problem::bad(what.refusal(&protect::name_of(doc, first, id))))
}

/// Breaks the links to masters that the command `what` breaks when it takes the shapes `ids` of `page`: the shapes they belong to are groups like any other after it. → whether there was one. The places of
/// the shapes of the page may be others then.
pub(crate) fn break_links(doc: &mut Document, page: u32, ids: &[u32], what: TakeApart) -> Result<bool, Problem> {
    let shapes = what.shapes(doc, page, ids)?;
    let links = what.links(doc, &shapes);
    if links.is_empty() {
        return Ok(false);
    }
    check_links(doc, &links, &shapes, what)?;
    let before = doc.clone();
    let mut linked = Linked::default();
    for at in &links {
        let Linked { places, markers } = Linked::below(doc, at);
        linked.places.extend(places);
        linked.markers.extend(markers);
    }
    // A shape a file gives no name goes by its master's: it keeps that name.
    let names: Vec<(ShapeRef, Arc<str>)> =
        links.iter().filter_map(|at| doc.shape(at).and_then(|shape| Some((at.clone(), numbered(&stem_of(doc, shape)?, shape.id))))).collect();
    let written = unlink_listed(doc, page, &linked.places, Some(&mut { MAX_LOCALISED_WORK }))?;
    for (at, name) in names {
        set_name(shape_mut(doc, page, &at.path).ok_or_else(went_away)?, name);
    }
    settle_carried(doc, Some(&before), page, &Changes { cells: written, ..Changes::default() })?;
    let moving: Vec<ShapeRef> = match what {
        TakeApart::Ungroup => shapes.iter().flat_map(|(_, at)| members_of(doc, at)).collect(),
        TakeApart::RemoveFromGroup | TakeApart::GroupOne => shapes.into_iter().map(|(_, at)| at).collect(),
        TakeApart::ConvertToGroup => Vec::new(),
    };
    release_guards(doc, page, &moving)?;
    keep_frames(doc, page, &linked.places);
    // Last: the places of the other shapes hold until a marker leaves its list.
    drop_markers(doc, page, linked.markers);
    Ok(true)
}

fn went_away() -> Problem {
    Problem::failed("the shape went away")
}

/// Group on one part of a shape made from a master: the whole shape keeps its master. Each part among `shapes`, which are the one named and what it holds,
/// takes its own cells, a marker holds its place so that the whole shape does not get it back, and a formula of the whole shape that reads it names it as the page does. No shape
/// changes its place in a list. The parts are done together, on one budget of work ([`MAX_LOCALISED_WORK`]). → whether there was a part: nothing is done for shapes that are none.
pub(in crate::draw::group) fn free_part(doc: &mut Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<bool, Problem> {
    let parts: Vec<ShapeRef> = shapes.iter().map(|(_, at)| at).filter(|at| doc.shape(at).is_some_and(|shape| is_part(shape))).cloned().collect();
    if parts.is_empty() {
        return Ok(false);
    }
    // The whole shapes the parts belong to, each once.
    let wholes: Vec<ShapeRef> =
        parts.iter().map(|at| linked_by(doc, at)).map(|at| (at.path.clone(), at)).collect::<BTreeMap<_, _>>().into_values().collect();
    let kept = wholes.iter().find_map(|at| kept_whole(&Worked::new(doc), at));
    if let Some(words) = kept {
        return Err(Problem::failed(words));
    }
    check_links(doc, &parts, shapes, TakeApart::GroupOne)?;
    let stood_for = parts_at(doc, page, parts.iter().map(|at| at.path.as_slice()));
    let mut linked = Linked::default();
    for at in &parts {
        let Linked { places, markers } = Linked::below(doc, at);
        linked.places.extend(places);
        linked.markers.extend(markers);
    }
    let leaving: HashSet<u32> = linked.places.iter().filter_map(|place| doc.shape(place).map(|shape| shape.id)).collect();
    let going: HashSet<&[u32]> = linked.places.iter().map(|at| at.path.as_slice()).collect();
    let rest: Vec<ShapeRef> =
        wholes.iter().flat_map(|at| Linked::below(doc, at).places).filter(|place| !going.contains(place.path.as_slice())).collect();
    // A shape a file gives no name goes by its master's: it keeps that name.
    let names: Vec<(ShapeRef, Arc<str>)> =
        parts.iter().filter_map(|at| doc.shape(at).and_then(|shape| Some((at.clone(), numbered(&stem_of(doc, shape)?, shape.id))))).collect();
    let before = doc.clone();
    let mut left = MAX_LOCALISED_WORK;
    let mut written = keep_names(doc, page, &rest, &leaving, &mut left)?;
    written.extend(unlink_listed(doc, page, &linked.places, Some(&mut left))?);
    for (at, name) in names {
        set_name(shape_mut(doc, page, &at.path).ok_or_else(went_away)?, name);
    }
    settle_carried(doc, Some(&before), page, &Changes { cells: written, ..Changes::default() })?;
    release_guards(doc, page, &parts)?;
    // The parts of the master that leave each group.
    let mut marked: BTreeMap<Vec<u32>, Vec<u32>> = BTreeMap::new();
    for (at, part) in parts.iter().zip(stood_for) {
        let up = at.path.split_last().map(|(_, up)| up.to_vec()).unwrap_or_default();
        marked.entry(up).or_default().extend(part);
    }
    let parents = marked.keys().map(|path| ShapeRef { owner: Owner::Page(page), path: path.clone() });
    let framed: Vec<ShapeRef> = wholes.into_iter().chain(parents).collect();
    keep_frames(doc, page, &framed);
    // A marker comes after the members, so that none of them changes its place before the parts leave.
    for (group, gone) in marked {
        leave_markers(doc, page, &group, gone.into_iter())?;
    }
    drop_markers(doc, page, linked.markers);
    Ok(true)
}

/// The members of the group at `at`.
fn members_of(doc: &Document, at: &ShapeRef) -> Vec<ShapeRef> {
    let count = doc.shape(at).map_or(0, |group| group.children.len());
    (0..count).filter_map(|k| u32::try_from(k).ok()).map(|k| at.child(k)).collect()
}

/// Makes each guarded cell of the shapes at `moving` that says where the shape is in its group the number it holds: the shape leaves the group, and the cell is carried to another frame.
fn release_guards(doc: &mut Document, page: u32, moving: &[ShapeRef]) -> Result<(), Problem> {
    for at in moving {
        let Some((_, up)) = at.path.split_last() else { continue };
        let by = Affine::of_pose(&Reader::new(doc).pose(&SheetRef::Shape(ShapeRef { owner: at.owner, path: up.to_vec() })));
        let (angle, flip_x, flip_y, _) = by.parts();
        let turned = angle != 0.0 || flip_x || flip_y;
        let Some(shape) = doc.shape(at) else { continue };
        let carried = [("PinX", true), ("PinY", true), ("Angle", turned), ("FlipX", flip_x), ("FlipY", flip_y)];
        let guarded = carried.into_iter().filter(|(_, carried)| *carried).filter_map(|(name, _)| {
            let cell = shape.sheet.cell(name).filter(|cell| cell.is_guarded())?;
            Some((CellAddr::direct(name), frozen(cell)?))
        });
        let sheet = with_cells(&shape.sheet, guarded.collect());
        if !Arc::ptr_eq(&sheet, &shape.sheet) {
            shape_mut(doc, page, &at.path).ok_or_else(went_away)?.sheet = sheet;
        }
    }
    Ok(())
}

/// Keeps the frame of each group of `shapes` that draws a figure of its own: the figure follows the frame by its formulas, and a frame fitted to the members alone would change it.
fn keep_frames(doc: &Document, page: u32, shapes: &[ShapeRef]) {
    let worked = Worked::new(doc);
    for at in shapes {
        if let Some(shape) = doc.shape(at)
            && !shape.children.is_empty()
            && draws_own_figure(&worked, at)
        {
            given::note(page, shape.id);
        }
    }
}

/// The shapes among `ids` of `page` that stand for no part of a shape made from a master: nothing is asked about a part at Convert to Group, so the window asks about these
/// alone. All of `ids` where they cannot be looked at: the command refuses them in its own words.
pub fn not_parts(doc: &Document, page: u32, ids: &[u32]) -> Vec<u32> {
    match scan::named(doc, page, ids) {
        Ok((_, shapes)) => shapes.into_iter().filter(|(_, at)| !doc.shape(at).is_some_and(|shape| is_part(shape))).map(|(id, _)| id).collect(),
        Err(_) => ids.to_vec(),
    }
}

/// What the window asks a person before the command `what` on the shapes `ids` of `page`: a shape that a lock or another rule keeps from it is not asked about.
pub fn question(doc: &Document, page: u32, ids: &[u32], what: TakeApart) -> Question {
    let split = if what == TakeApart::Ungroup { split_apart } else { protect::split_members };
    let Ok((free, _)) = split(doc, page, ids) else { return Question::None };
    let Ok(shapes) = what.shapes(doc, page, &free) else { return Question::None };
    if what.links(doc, &shapes).is_empty() {
        return Question::None;
    }
    let mut trial = doc.clone();
    match break_links(&mut trial, page, &free, what).and_then(|_| what.run(&mut trial, page, &free)) {
        Ok(()) => Question::Ask,
        Err(_) => Question::Refused,
    }
}
