//! Group and ungroup (a group is a `Shape` of `Type` `Group` whose `Shapes` hold its members; a member's cells are in the frame of its group).
//! Members are carried between frames by [`super::lift`].
//!
//! The rules are in `docs/commands/shapes.md`, "Group and Ungroup": the frame and place of a new group, one shape alone,
//! Group on one member, which takes it out as [`super::members::remove_from_group`] does and brings the new group to the front,
//! and Ungroup, which leaves a connector glued to the group a plain point. A shape
//! with a data graphic is ungrouped as `docs/commands/data.md`, "Data graphics on shapes", says (`release_groups`,
//! `data_graphic::keep_icon_numbers`). Neither command routes a connector again or changes a `Connect` row: glue is by `ID`, and a formula that
//! reaches a member by `Sheet.<id>` or `PAR(PNT(...))` finds it where it is. Both make the line jumps
//! again.

pub mod convert_group;
pub mod from_master;
pub mod group_drop;
pub mod inside;

mod dead_handles;
pub(super) mod empty;
pub(super) mod lift;
pub(super) mod local;
pub(super) mod member_flag;
pub(super) mod members;
pub(super) mod nested;
mod own;
mod passed_over;
mod rebuilt;
pub(super) mod refit;
pub(crate) mod tables;

pub use passed_over::only_callouts;
pub(crate) use passed_over::split_apart;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{
    Cell, CellAddr, CellName, Connects, Document, Links, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeList, ShapeRef, ShapeType, Sheet,
    SheetRef,
};

use super::arrange::{Rect, Stack, order_alone, put_siblings, siblings};
use super::container::regroup::{self, Regroup};
use super::jumps::refresh_regrouped;
use super::lift::{Affine, Lift, POSE_CELLS, frame_cells, lift};
use super::local::localise_geometry;
use super::members::take_out;
use super::nested::tie_to_group;
use super::read::Reader;
use super::remap::freeze_refs_keeping;
use super::route::P;
use super::scan::{self, Scan};
use super::settle::settle_carried;
use super::shapes::deleted_part::{leave_markers, parts_at};
use super::shapes::unglue_connectors;
use super::worked::Worked;
use super::{Problem, checked, shape_mut};
use crate::stencil::number_text;
use from_master::{TakeApart, depth_beside, part_kept_whole};
use own::{Stay, fit_boxes, free_of_places, leaving_all, staying, tie_to_parents, ungrouped_ids};
use rebuilt::{placed_paths, replace_groups_by_members};

/// The deepest a group may make shapes nest: 90 levels. The model allows 200 (`MAX_SHAPE_DEPTH`), but the reader of a file takes XML 200 elements deep
/// and a level of group costs two (`Shape` and `Shapes`), so a drawing nested past about 98 levels could be saved and not read again.
pub const MAX_GROUP_DEPTH: usize = 90;

/// The most members one `shape.ungroup` takes apart, the members of every group named together: as many as a page holds, so that Ungroup takes a whole selection.
pub const MAX_UNGROUP_MEMBERS: usize = diacraft_doc::MAX_SHAPES_PER_PAGE;

/// What `shape.group` made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grouped {
    /// The new group's `ID`.
    pub id: u32,
    /// How many shapes it holds directly.
    pub members: usize,
    /// Whether the group was made of one member of a group, which was taken out of it first ((A)).
    pub out_of_group: bool,
}

/// The shapes that an ungroup named, those inside another of them left out.
struct ToTake {
    /// The groups that are taken apart: each holds members of its own besides those of a data graphic.
    groups: Vec<(u32, ShapeRef)>,
    /// The shapes with no members.
    rest: Vec<(u32, ShapeRef)>,
}

/// What `shape.ungroup` did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Ungrouped {
    /// How many groups were taken apart.
    pub groups: usize,
    /// The `ID`s of the shapes that were their members, in the order of the drawing.
    pub members: Vec<u32>,
}

fn note_work(n: usize) {
    crate::tally::draw::group_step(n);
}

/// Which ends of the connectors among `ids` are glued: `(ID, false)` for the begin and `(ID, true)` for the end. One pass over the page's `Connect`
/// rows.
pub(super) fn glued_ends(doc: &Document, page: u32, ids: &HashSet<u32>) -> HashSet<(u32, bool)> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects
        .iter()
        .filter(|c| ids.contains(&c.from_sheet))
        .filter_map(|c| match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => Some((c.from_sheet, false)),
            Some("EndX" | "EndY") => Some((c.from_sheet, true)),
            _ => None,
        })
        .collect()
}

/// The points that make the box of a shape in its parent's frame: its four corners carried through its pose, or for a one-dimensional shape its two ends and
/// **nothing else** (the box a `.odg` reader makes of a group counts a line by its two ends, and the writer holds a new group to that
/// box; a route that leaves the box of the ends is no part of the group's frame, so that the session's frame and the reopen's are one).
pub(super) fn parent_points(reader: &Reader<'_>, at: &ShapeRef) -> Vec<P> {
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_one_d(&sheet) {
        let end = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
        vec![end("BeginX", "BeginY"), end("EndX", "EndY")]
    } else {
        let pose = reader.pose(&sheet);
        let (w, h) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(|p| pose.up(p)).to_vec()
    }
}

/// The group shape: a pin at the middle of its box, the box's size, and a local pin at the middle by formula. Linked to the root style, as a
/// connector is, so that the group properties it reads (`DisplayMode`, `SelectMode`) are the root style's.
fn group_shape(id: u32, rect: &Rect, members: Vec<Arc<Shape>>) -> Shape {
    let (width, height) = (rect.x1 - rect.x0, rect.y1 - rect.y0);
    let middle = rect.middle();
    let length = |v: f64| Cell::constant(diacraft_doc::Value::from_text(&number_text(v))).with_unit("IN");
    let half = |source: &str, v: f64| Cell::with_formula(source, Some(diacraft_doc::Value::from_text(&number_text(v)))).with_unit("IN");
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, cell) in [
        ("PinX", length(middle.0)),
        ("PinY", length(middle.1)),
        ("Width", length(width)),
        ("Height", length(height)),
        ("LocPinX", half("Width*0.5", width / 2.0)),
        ("LocPinY", half("Height*0.5", height / 2.0)),
    ] {
        sheet.cells.insert(CellName::new(name), cell);
    }
    Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children: ShapeList::from_vec(members), ..Shape::new(id) }
}

/// The cells to work out after shapes have a new parent: the pose cells of each, the cells it wrote, and the cells of its own that carry a point
/// between frames. `shapes` is each shape's `ID` and where it is now, and `written` the names of the cells written under each, in the same order
/// ([`lift()`] gives them so): one pass, linear in the shapes and the cells.
pub(super) fn reparent_changes(doc: &Document, shapes: &[(u32, ShapeRef)], written: &[Vec<&'static str>]) -> Vec<(SheetRef, CellAddr)> {
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    for ((_, at), names) in shapes.iter().zip(written) {
        note_work(1 + names.len());
        let sheet = SheetRef::Shape(at.clone());
        changed.extend(POSE_CELLS.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
        changed.extend(names.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
        if let Some(shape) = doc.shape(at) {
            changed.extend(frame_cells(&shape.sheet).into_iter().map(|addr| (sheet.clone(), addr)));
        }
    }
    changed
}

/// How many levels of shapes `shape` holds, itself counted: 1 for a shape with no members. Iterative, and no deeper than the model allows.
pub(super) fn levels(shape: &Shape) -> usize {
    let mut deepest = 1_usize;
    // The list being walked, the place of the next shape in it, and the level its shapes are at.
    let mut stack: Vec<(&ShapeList, usize, usize)> = vec![(&shape.children, 0, 2)];
    while let Some(frame) = stack.last_mut() {
        let (list, at, level) = *frame;
        let Some(member) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        deepest = deepest.max(level);
        if level < MAX_SHAPE_DEPTH && !member.children.is_empty() {
            stack.push((&member.children, 0, level + 1));
        }
    }
    deepest
}

// ---- group -----------------------------------------------------------------------------------------------------------------------

/// Whether `shape` is a group that holds no members and is no instance of a master's: what Convert to Group makes of a plain shape or of a part of an instance ((B)),
/// and what a file may hold. (An instance of a group master with no local members takes its members from the master.)
pub(crate) fn is_memberless_group(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && shape.children.is_empty() && shape.master.is_none()
}

/// Whether the one shape named, at `at`, may be grouped by itself: a shape that is neither a group nor a guide. A member of a group is
/// taken out of its group first ((A)).
fn check_alone(doc: &Document, at: &ShapeRef) -> Result<(), Problem> {
    let Some(shape) = doc.shape(at) else { return Err(Problem::failed("the shape went away")) };
    if shape.kind == ShapeType::Group || !shape.children.is_empty() {
        return Err(Problem::bad("a group is not grouped by itself: name another shape with it (a shape named with the group it is in counts once)"));
    }
    if shape.kind == ShapeType::Guide {
        return Err(Problem::bad("a guide is not grouped by itself"));
    }
    Ok(())
}

/// Makes a group of the shapes named ((A)) and of what the containers among them hold, with an `ID` above `above` and
/// above every `ID` on the page.
pub(crate) fn group_shapes(doc: &mut Document, page: u32, ids: &[u32], above: u32) -> Result<Grouped, Problem> {
    let (scan, shapes) = scan::named(doc, page, ids)?;
    let named = scan::outermost(shapes);
    let shapes = regroup::with_held(doc, page, named.clone(), "grouped")?;
    // The one member named alone: it is taken out of its group, with what it holds, before the new one is made. With it, how deep in the drawing it then stands.
    let member = match named.as_slice() {
        [] => return Err(Problem::bad("a group needs a shape")),
        [(id, only)] => {
            // A shape that draws a container of a master is refused in the words that say so, a group or not.
            let kept = part_kept_whole(&Worked::new(doc), only);
            if let Some(words) = kept {
                return Err(Problem::failed(words));
            }
            // A container named alone is grouped with what it holds.
            if shapes.len() == 1 {
                check_alone(doc, only)?;
            }
            (only.path.len() > 1).then(|| (*id, depth_beside(doc, only)))
        }
        _ => None,
    };
    // The `ID` is chosen while the page holds every shape, so that a group that goes with its last member gives its own `ID` to nobody.
    let id = new_id(&scan, above)?;
    let made = match member {
        None => group_list(doc, page, shapes, id)?,
        Some((member, depth)) => {
            let (_, mut now) = take_out(doc, page, &[member], TakeApart::GroupOne)?;
            // A part of a group inside a shape made from a master goes on up until it stands beside that shape.
            while now.iter().any(|(_, at)| at.path.len() > depth) {
                let ids: Vec<u32> = now.iter().map(|(id, _)| *id).collect();
                now = take_out(doc, page, &ids, TakeApart::GroupOne)?.1;
            }
            let made = group_list(doc, page, now, id)?;
            // The reference application puts the new group in front of everything, not where the group the member left stands: Bring to Front.
            order_alone(doc, page, &[id], Stack::Front)?;
            Grouped { out_of_group: true, ..made }
        }
    };
    // Which of two crossing connectors jumps goes by the order and by the groups they are in.
    refresh_regrouped(doc, page, &[id])?;
    Ok(made)
}

/// Makes the group `id` of `shapes`, which are in one list.
fn group_list(doc: &mut Document, page: u32, shapes: Vec<(u32, ShapeRef)>, id: u32) -> Result<Grouped, Problem> {
    let parent: Vec<u32> = shapes.first().and_then(|(_, at)| at.path.split_last().map(|(_, up)| up.to_vec())).unwrap_or_default();
    if shapes.iter().any(|(_, at)| at.path.split_last().map(|(_, up)| up) != Some(parent.as_slice())) {
        return Err(Problem::failed("shapes that are in different groups cannot be grouped together yet"));
    }
    check_members(doc, page, &parent, &shapes)?;
    let before = doc.clone();
    let regroup = Regroup::grouped(doc, page, &parent, &shapes, id)?;
    let member_ids: HashSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let rect = {
        let reader = Reader::new(doc);
        Rect::of(shapes.iter().flat_map(|(_, at)| parent_points(&reader, at)))?
    };
    for v in [rect.x0, rect.y0, rect.x1, rect.y1] {
        checked("the box of the group", v)?;
    }
    // A guide grouped is in the group's frame, where the formulas of the shapes held to it would read its pin: they are released first, while its pin is
    // the page's, and stay where they are.
    let guides: HashSet<u32> =
        shapes.iter().filter(|(_, at)| doc.shape(at).is_some_and(|s| s.kind == diacraft_doc::ShapeType::Guide)).map(|(id, _)| *id).collect();
    crate::snap::hold::release_holders(doc, page, &guides, &HashSet::new())?;
    crate::snap::hold::free_held_ends(doc, page, &shapes)?;
    regroup::part(doc, page, &parent, &member_ids)?;
    // The members' cells go into the group's frame, whose origin is the box's lower-left corner.
    let items: Vec<Lift> = shapes.iter().map(|(id, at)| Lift { id: *id, at: at.clone(), by: Affine::translation(-rect.x0, -rect.y0) }).collect();
    let written = lift(doc, &items, &glued_ends(doc, page, &member_ids))?;
    // A part of a master's shape that goes into the group is no more a member of its instance, which would be given it again.
    let parts = parts_at(doc, page, shapes.iter().map(|(_, at)| at.path.as_slice()));
    let group_ref = put_group(doc, page, &parent, &shapes, |members| group_shape(id, &rect, members))?;
    leave_markers(doc, page, &parent, parts.into_iter().flatten())?;
    // The cells to work out: the group's own, and what moved into it.
    let moved: Vec<(u32, ShapeRef)> =
        (0..shapes.len()).map(|k| (shapes.get(k).map_or(0, |(id, _)| *id), group_ref.child(u32::try_from(k).unwrap_or(u32::MAX)))).collect();
    // An instance that becomes a member carries its master's geometry itself (so that a reader that does not know
    // the master draws it). Every member holds its size and its pin as formulas of the group. The formulas keep
    // the numbers the cells held, so nothing that reads them is worked out again.
    let members: Vec<ShapeRef> = moved.iter().map(|(_, at)| at.clone()).collect();
    localise_geometry(doc, page, &members)?;
    let came_from = ShapeRef { owner: Owner::Page(page), path: parent.clone() };
    let old_parent = if parent.is_empty() { None } else { doc.shape(&came_from).map(|shape| shape.id) };
    tie_to_group(doc, id, &group_ref, &members, old_parent)?;
    // Before the lines are looked at: a group that holds 8 keeps its members in their way.
    member_flag::mark_groups_of(doc, &members)?;
    regroup.seat(doc, page, <[u32]>::to_vec)?;
    let mut changed = reparent_changes(doc, &moved, &written);
    let group_sheet = SheetRef::Shape(group_ref);
    changed.extend(["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| (group_sheet.clone(), CellAddr::direct(name))));
    settle_carried(doc, Some(&before), page, &Changes { cells: changed, ..Changes::default() })?;
    regroup.fit(doc, page)?;
    Ok(Grouped { id, members: shapes.len(), out_of_group: false })
}

/// Refuses in words shapes of the list inside the shape at `parent` that are not grouped: the parts of a container of a design and of a data graphic, which are drawn by their members,
/// and shapes that would be nested too deeply. The group is one level deeper than the members were, and a file holds no shapes nested deeper than the model
/// allows.
fn check_members(doc: &Document, page: u32, parent: &[u32], shapes: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    if !parent.is_empty() {
        members::refuse_design(doc, &ShapeRef { owner: Owner::Page(page), path: parent.to_vec() })?;
    }
    for (id, at) in shapes {
        members::refuse_graphic_member(doc, *id, at, "grouped")?;
    }
    let deepest = shapes.iter().filter_map(|(_, at)| doc.shape(at)).map(|shape| levels(shape)).max().unwrap_or(1);
    if parent.len().saturating_add(1).saturating_add(deepest) > MAX_GROUP_DEPTH {
        return Err(Problem::failed(format!("shapes are nested too deeply to group (at most {MAX_GROUP_DEPTH} levels)")));
    }
    Ok(())
}

/// Puts the group that `make` makes of the shapes `shapes`, all in the list inside the shape at `parent`, in the place of the topmost of them. → where it is.
fn put_group(
    doc: &mut Document,
    page: u32,
    parent: &[u32],
    shapes: &[(u32, ShapeRef)],
    make: impl FnOnce(Vec<Arc<Shape>>) -> Shape,
) -> Result<ShapeRef, Problem> {
    let list = siblings(doc, page, parent).ok_or_else(|| Problem::failed("the list of shapes went away"))?;
    let picked: BTreeSet<usize> = shapes.iter().filter_map(|(_, at)| at.path.last().and_then(|i| usize::try_from(*i).ok())).collect();
    let top = picked.last().copied().unwrap_or(0);
    let members: Vec<Arc<Shape>> = list.iter().enumerate().filter(|(i, _)| picked.contains(i)).map(|(_, s)| Arc::clone(s)).collect();
    let group = Arc::new(make(members));
    let mut rebuilt: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    let mut group_at = 0_usize;
    for (i, shape) in list.iter().enumerate() {
        if i == top {
            group_at = rebuilt.len();
            rebuilt.push(Arc::clone(&group));
        }
        if !picked.contains(&i) {
            rebuilt.push(Arc::clone(shape));
        }
    }
    put_siblings(doc, page, parent, ShapeList::from_vec(rebuilt))?;
    let mut path = parent.to_vec();
    path.push(u32::try_from(group_at).map_err(|_| Problem::failed("too many shapes"))?);
    Ok(ShapeRef { owner: Owner::Page(page), path })
}

/// The `ID` of a new shape: above every one on the page and above `above`; the page has room for one more.
pub(super) fn new_id(scan: &Scan, above: u32) -> Result<u32, Problem> {
    if scan.count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    scan.highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

// ---- ungroup ---------------------------------------------------------------------------------------------------------------------

/// Whether `shape.ungroup` of the shapes named takes nothing apart: every shape with members among them holds only its data graphic's, there is one, and none is a group with no members,
/// which Ungroup makes a plain shape. Such a call leaves the drawing as it is and makes one undo step, named "Ungroup".
pub(crate) fn ungroup_takes_nothing_apart(doc: &Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    let (_, shapes) = scan::named(doc, page, ids)?;
    let named = scan::outermost(shapes);
    if !empty::among(doc, &named).is_empty() {
        return Ok(false);
    }
    let mut graphic = false;
    for (_, at) in named {
        let Some(shape) = doc.shape(&at) else { continue };
        if shape.children.is_empty() {
            continue;
        }
        if super::data_graphic::only_members(doc, shape) {
            graphic = true;
        } else {
            return Ok(false);
        }
    }
    Ok(graphic)
}

/// The shapes `ids` of `page` as an ungroup takes them.
fn to_take(doc: &Document, page: u32, ids: &[u32]) -> Result<ToTake, Problem> {
    let (_, shapes) = scan::named(doc, page, ids)?;
    let (with_members, rest): (Vec<_>, Vec<_>) =
        scan::outermost(shapes).into_iter().partition(|(_, at)| doc.shape(at).is_some_and(|s| !s.children.is_empty()));
    // A shape whose only members are its data graphic's was no group before its graphic: Ungroup takes nothing apart and leaves it as it is.
    let own = |at: &ShapeRef| !doc.shape(at).is_some_and(|s| super::data_graphic::only_members(doc, s));
    Ok(ToTake { groups: with_members.into_iter().filter(|(_, at)| own(at)).collect(), rest })
}

/// Takes apart the groups among the shapes named. A group with no members is made a plain shape again, nothing else of it changing, or goes where it shows nothing; any other
/// shape named that holds no members is left alone. A shape whose only members are its data graphic's is left as it is; one that holds members of its own besides them is
/// taken apart with them, and its graphic's members stay shapes of the page.
pub(crate) fn ungroup_shapes(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Ungrouped, Problem> {
    let ToTake { groups, rest } = to_take(doc, page, ids)?;
    let members = check_ungroupable(doc, page, &groups)?;
    // The plain shapes keep their places in their lists, so they are made first; the members of the other groups are lifted after, and the emptied groups that go are deleted last.
    let plain = empty::among(doc, &rest);
    let going_empty = empty::make_plain(doc, page, &plain)?;
    let going_empty_set: HashSet<u32> = going_empty.iter().copied().collect();
    let plain_ids: Vec<u32> = plain.iter().map(|(id, _)| *id).filter(|id| !going_empty_set.contains(id)).collect();
    if groups.is_empty() {
        if !going_empty.is_empty() {
            crate::draw::delete_shapes(doc, page, &going_empty)?;
        }
        return Ok(Ungrouped { groups: plain.len(), members: plain_ids });
    }
    let before = doc.clone();
    // A container lets go of what it holds.
    let containers = super::container::let_go(doc, page, &groups)?;
    // A table's cells take their lines while the lines are still members beside them. Lines left with nothing go as a group does, with the glue to them.
    let emptied = tables::ungroup::take_lines(doc, page, &groups)?;
    // The groups that show words or a figure of their own stay as plain shapes, in front of their former members or behind them.
    let stays: Vec<Option<Stay>> = {
        let worked = Worked::new(doc);
        groups.iter().map(|(_, at)| doc.shape(at).and_then(|shape| staying(&worked, at, shape))).collect()
    };
    // Each member, with the map that carries its cells out of its group.
    let mut items: Vec<Lift> = Vec::with_capacity(members);
    {
        let reader = Reader::new(doc);
        for (_, at) in &groups {
            let by = Affine::of_pose(&reader.pose(&SheetRef::Shape(at.clone())));
            let members = doc.shape(at).map_or(0, |g| g.children.len());
            for k in 0..members {
                let k = u32::try_from(k).map_err(|_| Problem::failed("too many shapes"))?;
                let member = at.child(k);
                items.push(Lift { id: doc.shape(&member).map_or(0, |s| s.id), at: member, by });
            }
        }
    }
    let member_ids: HashSet<u32> = items.iter().map(|i| i.id).collect();
    let staying_ids: HashSet<u32> = groups.iter().zip(&stays).filter_map(|((id, _), stay)| stay.map(|_| *id)).collect();
    let gone: BTreeSet<u32> = groups.iter().map(|(id, _)| *id).filter(|id| !staying_ids.contains(id)).chain(emptied).collect();
    let regroup = Regroup::left(doc, page, &leaving_all(doc, &groups, &stays), "ungrouped")?;
    // The members of a data graphic that a group taken apart held are left shapes of the page, whose icons show what they showed.
    let places: Vec<ShapeRef> = groups.iter().map(|(_, at)| at.clone()).collect();
    super::data_graphic::keep_icon_numbers(doc, page, &places)?;
    // What the page keeps of a group that is going: the formulas that name it, the connectors glued to it and the `Connect` rows that name it. A shape that stays keeps
    // what names it; only the formulas of its former members that name it become numbers, so that they do not follow it, but the cells of an end whose `Connect` row stays.
    let unglued = release_groups(doc, page, &items, &gone)?;
    if !staying_ids.is_empty() {
        let kept = staying_ends(doc, page, &gone);
        freeze_names_of(doc, page, &items, &staying_ids, &kept)?;
        free_of_places(doc, page, &groups, &stays, &member_ids)?;
    }
    let written = lift(doc, &items, &glued_ends(doc, page, &member_ids))?;
    // Where each member is once the groups are replaced by their members: known from the rebuild, not found again by `ID`, which a page that holds
    // an `ID` twice would answer with the other shape.
    let counts: Vec<usize> = groups.iter().map(|(_, at)| doc.shape(at).map_or(0, |g| g.children.len())).collect();
    let rebuilt = replace_groups_by_members(doc, page, &groups, &stays)?;
    let (paths, staying_at) = placed_paths(&rebuilt, &groups, &counts, &stays);
    let now: Vec<(u32, ShapeRef)> = items.iter().zip(paths).map(|(item, at)| (item.id, at)).collect();
    regroup.seat(doc, page, |list| rebuilt.first_member_path(list))?;
    tie_to_parents(doc, &groups, &counts, &now, &staying_at)?;
    // The shape that stays is no container any more, and has no data graphic: its members stand beside it.
    for ((id, _), at) in groups.iter().zip(&staying_at) {
        let Some(at) = at else { continue };
        if containers.contains(id) {
            super::container::unmark(doc, page, at)?;
        }
        if doc.shape(at).is_some_and(|shape| super::data_graphic::has_graphic(doc, shape)) {
            super::data_graphic::host::unwrite(doc, page, at)?;
        }
    }
    // The cells to work out: what was carried, and the ends of the connectors that were glued to a group.
    let changed = reparent_changes(doc, &now, &written).into_iter().chain(unglued_cells(doc, page, &unglued)?).collect();
    let changes = Changes { cells: changed, removed: gone.iter().copied().collect(), ..Changes::default() };
    settle_carried(doc, Some(&before), page, &changes)?;
    fit_boxes(doc, page, &groups, &staying_at)?;
    dead_handles::take_away(doc, page, &staying_at)?;
    let ids = ungrouped_ids(&groups, &counts, &now, &stays);
    refresh_regrouped(doc, page, &ids)?;
    if !going_empty.is_empty() {
        crate::draw::delete_shapes(doc, page, &going_empty)?;
    }
    Ok(Ungrouped { groups: groups.len().saturating_add(plain.len()), members: ids.into_iter().chain(plain_ids).collect() })
}

/// Refuses in words a group of `groups`, each holding members of its own, that cannot be taken apart: one that holds a shape on a locked layer, a container that a lock keeps, groups of too many members,
/// and a shape of a stencil whose link to its master still stands ([`from_master`]). → how many members they hold.
fn check_ungroupable(doc: &Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<usize, Problem> {
    // A group that holds a shape on a locked layer is not taken apart: its members' cells and the formulas that name it would be rewritten.
    let named: Vec<u32> = groups.iter().map(|(id, _)| *id).collect();
    super::layers::refuse_locked_in_group(doc, page, &named, "ungrouped")?;
    super::container::refuse_kept_among(doc, page, groups)?;
    // One id may name a group of any number of members, so the members are counted, not the ids, before any of them is handled.
    let members = groups.iter().fold(0_usize, |sum, (_, at)| sum.saturating_add(doc.shape(at).map_or(0, |g| g.children.len())));
    if members > MAX_UNGROUP_MEMBERS {
        return Err(Problem::failed(format!(
            "an ungroup takes apart at most {MAX_UNGROUP_MEMBERS} members at a time, and these groups hold {members}: ungroup fewer groups, or the inner ones first"
        )));
    }
    from_master::refuse_linked(doc, groups, TakeApart::Ungroup)?;
    Ok(members)
}

/// What the page keeps of the groups `gone`, which are about to be deleted with the members `items` carried out of them (an ungroup, and the removal of a group's last member from
/// it, the same): a formula of a member (or of anything inside one) that names a group that is going would be worked out against a shape that is not there, and saved
/// naming nothing, so each such cell is the constant of its cached value; a connector glued to a group itself is left with that end a plain point where it was; and no
/// `Connect` row names a group that is gone. It comes before the lift, which leaves a connector's pose cells to their formulas and so must see which still have one. A plain point is
/// then a constant, and is carried out with the cells of the connector, which may be a member. → the `ID`s of the connectors that were glued to a group.
pub(super) fn release_groups(doc: &mut Document, page: u32, items: &[Lift], gone: &BTreeSet<u32>) -> Result<Vec<u32>, Problem> {
    let named: HashSet<u32> = gone.iter().copied().collect();
    let kept = staying_ends(doc, page, gone);
    freeze_names_of(doc, page, items, &named, &kept)?;
    let unglued = unglue_connectors(doc, page, gone)?;
    if let Some(p) = super::page_mut(doc, page) {
        let kept = p.connects.iter().filter(|c| !gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet)).cloned().collect();
        p.connects = Connects::from_vec(kept);
    }
    // A group that goes keeps no link to data and no value of the simulation; the members carried out of it keep theirs.
    // No container or callout keeps a tie to it.
    super::data_linking::forget_shapes(doc, page, gone);
    crate::solutions::process::simulation::follow::forget_shapes(doc, page, gone)?;
    super::container::release(doc, page, gone)?;
    Ok(unglued)
}

/// The cells of the connectors `unglued` ([`release_groups`]) whose ends were made plain points, which the recalculation is told of. The connectors are anywhere on the page, found by
/// their `ID` as `unglue_connectors` found them, in one walk of it.
pub(super) fn unglued_cells(doc: &Document, page: u32, unglued: &[u32]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut changed = Vec::new();
    if unglued.is_empty() {
        return Ok(changed);
    }
    let wanted: HashSet<u32> = unglued.iter().copied().collect();
    let found = scan::scan(doc, page, &wanted)?;
    for id in unglued {
        if let Some(at) = found.found.get(id) {
            let sheet = SheetRef::Shape(at.clone());
            changed.extend(["BeginX", "BeginY", "EndX", "EndY"].map(|name| (sheet.clone(), CellAddr::direct(name))));
        }
    }
    Ok(changed)
}

/// The ends of connectors whose `Connect` row stays on `page`: `(ID, false)` for a begin and `(ID, true)` for an end. A row stays when neither of its shapes is in `gone`.
fn staying_ends(doc: &Document, page: u32, gone: &BTreeSet<u32>) -> HashSet<(u32, bool)> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects
        .iter()
        .filter(|c| !gone.contains(&c.from_sheet) && !gone.contains(&c.to_sheet))
        .filter_map(|c| match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => Some((c.from_sheet, false)),
            Some("EndX" | "EndY") => Some((c.from_sheet, true)),
            _ => None,
        })
        .collect()
}

/// Makes each cell of the members in `items`, and of everything inside them, whose formula names a shape in `named` the constant of its cached value,
/// leaving the cells of an end in `kept` alone. Iterative, and no deeper than the model allows; one pass over the members' sheets.
fn freeze_names_of(doc: &mut Document, page: u32, items: &[Lift], named: &HashSet<u32>, kept: &HashSet<(u32, bool)>) -> Result<(), Problem> {
    let mut stack: Vec<ShapeRef> = items.iter().map(|item| item.at.clone()).collect();
    while let Some(at) = stack.pop() {
        let Some(shape) = doc.shape(&at) else { continue };
        note_work(1);
        let mut keep: Vec<&str> = Vec::new();
        if kept.contains(&(shape.id, false)) {
            keep.extend(["BeginX", "BeginY", "BegTrigger"]);
        }
        if kept.contains(&(shape.id, true)) {
            keep.extend(["EndX", "EndY", "EndTrigger"]);
        }
        let (frozen, members) = (freeze_refs_keeping(&shape.sheet, named, &keep), shape.children.len());
        if !Arc::ptr_eq(&frozen, &shape.sheet) {
            shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("a member went away"))?.sheet = frozen;
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            for k in 0..members {
                stack.push(at.child(u32::try_from(k).map_err(|_| Problem::failed("too many shapes"))?));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/group/tests.rs"]
mod tests;
