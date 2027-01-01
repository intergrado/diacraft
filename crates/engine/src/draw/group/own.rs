//! A group that shows words or a figure of its own when it is taken apart: the shape stays as a plain shape, in front of its former members or behind them
//! as `DisplayMode` says. Its box is made to fit the figure that it draws.

use std::collections::HashSet;

use diacraft_doc::{Document, FormulaSlot, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};
use diacraft_render::OwnDrawing;

use super::nested::tie_to_group;
use crate::draw::align_box::fit_figures;
use crate::draw::container::regroup::Left;
use crate::draw::lift::POSE_CELLS;
use crate::draw::remap::{cells, frozen, with_cells};
use crate::draw::worked::Worked;
use crate::draw::{Problem, shape_mut, shows_something};
use crate::formatting::{draws_own_figure, same_cell_of};

/// The cells that say where the ends of a line are in its frame.
const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// A group that stays as a plain shape when taken apart, and where it stands among its former members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stay {
    /// Whether it stands behind its former members (`DisplayMode` 1), not in front of them.
    pub(super) behind: bool,
}

/// Whether the group at `at` shows something of its own and stays as a plain shape: a text that is not empty, hidden by `HideText` or not, or a figure that paints. A group with a data graphic
/// stays with its words too, and the graphic goes from it ([`crate::draw::data_graphic::host::unwrite`]).
pub(super) fn staying(worked: &Worked<'_>, at: &ShapeRef, shape: &Shape) -> Option<Stay> {
    let mode = worked.number_named(&SheetRef::Shape(at.clone()), "DisplayMode").unwrap_or(2.0);
    let place = OwnDrawing::of(mode);
    if place == OwnDrawing::Hidden {
        return None;
    }
    let own = has_words(shape) || draws_own_figure(worked, at);
    own.then_some(Stay { behind: place == OwnDrawing::Behind })
}

/// Whether `shape` holds a text that is not empty: a character or a field, hidden by `HideText` or not.
pub(super) fn has_words(shape: &Shape) -> bool {
    shape.text.as_deref().is_some_and(|text| shows_something(&text.parts))
}

/// The group `shape` as the plain shape it becomes when it stays: its type is `Shape` and it holds no members, nothing else changed.
pub(super) fn plain(shape: &Shape) -> Shape {
    let mut plain = shape.clone();
    plain.kind = ShapeType::Shape;
    plain.edit_members(|members| *members = ShapeList::default());
    plain
}

/// Makes each cell of the groups that stay, among `groups`, whose formula reads the place of one of the `members` that leave them the number it holds: the place is told in another frame from then on.
pub(super) fn free_of_places(
    doc: &mut Document,
    page: u32,
    groups: &[(u32, ShapeRef)],
    stays: &[Option<Stay>],
    members: &HashSet<u32>,
) -> Result<(), Problem> {
    for ((_, at), _) in groups.iter().zip(stays).filter(|(_, stay)| stay.is_some()) {
        let Some(shape) = doc.shape(at) else { continue };
        let reads_a_place =
            |source: &str| POSE_CELLS.iter().chain(&ENDS).any(|name| same_cell_of(source, name).iter().any(|id| members.contains(id)));
        let changed = cells(&shape.sheet).into_iter().filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            // Only a formula that names a sheet can read another's cell.
            (formula.source.contains('!') && reads_a_place(&formula.source)).then(|| Some((addr, frozen(cell)?)))?
        });
        let sheet = with_cells(&shape.sheet, changed.collect());
        shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the group went away"))?.sheet = sheet;
    }
    Ok(())
}

/// Makes the box of each shape that stays of `groups`, at `staying`, fit the figure it draws. One inside a group is tied to that group again, as [`tie_to_parents`] tied it.
pub(super) fn fit_boxes(doc: &mut Document, page: u32, groups: &[(u32, ShapeRef)], staying: &[Option<ShapeRef>]) -> Result<(), Problem> {
    let shapes: Vec<(u32, ShapeRef)> = groups.iter().zip(staying).filter_map(|((id, _), at)| Some((*id, at.clone()?))).collect();
    for at in fit_figures(doc, page, &shapes)? {
        let Some((_, up)) = at.path.split_last().filter(|(_, up)| !up.is_empty()) else { continue };
        let parent = ShapeRef { owner: at.owner, path: up.to_vec() };
        let Some(id) = doc.shape(&parent).map(|shape| shape.id) else { continue };
        tie_to_group(doc, id, &parent, &[at], None)?;
    }
    Ok(())
}

/// The groups `groups` as their members leave each: one with nothing of its own goes, and one that stays stays as a plain shape, behind its members or after them.
pub(super) fn leaving_all<'a>(doc: &Document, groups: &'a [(u32, ShapeRef)], stays: &[Option<Stay>]) -> Vec<Left<'a>> {
    let members =
        |at: &ShapeRef| -> Vec<u32> { doc.shape(at).map(|group| group.children.iter().map(|member| member.id).collect()).unwrap_or_default() };
    groups
        .iter()
        .zip(stays)
        .map(|((id, at), stay)| Left {
            id: *id,
            at,
            leaving: members(at),
            goes: stay.is_none(),
            members_before: stay.is_some_and(|stay| !stay.behind),
        })
        .collect()
}

/// A group that was a member of a group leaves its members in that group: they are tied to it, with the shape that stays there, as `shape.group` ties the members it makes,
/// where the ties to the group that went were made numbers before. The ties keep the numbers, so nothing is worked out again.
pub(super) fn tie_to_parents(
    doc: &mut Document,
    groups: &[(u32, ShapeRef)],
    counts: &[usize],
    members: &[(u32, ShapeRef)],
    staying: &[Option<ShapeRef>],
) -> Result<(), Problem> {
    let mut from = 0_usize;
    for (k, ((_, at), count)) in groups.iter().zip(counts).enumerate() {
        let upto = from.saturating_add(*count);
        let lifted = members.get(from..upto).unwrap_or_default();
        from = upto;
        let stay = staying.get(k).cloned().flatten();
        let Some(parent) =
            stay.as_ref().or_else(|| lifted.first().map(|(_, first)| first)).and_then(|first| first.path.split_last()).filter(|_| at.path.len() > 1)
        else {
            continue;
        };
        let parent = ShapeRef { owner: at.owner, path: parent.1.to_vec() };
        let Some(parent_id) = doc.shape(&parent).map(|shape| shape.id) else { continue };
        let mut tied: Vec<ShapeRef> = lifted.iter().map(|(_, member)| member.clone()).collect();
        if let Some(stay) = stay {
            tied.push(stay);
        }
        tie_to_group(doc, parent_id, &parent, &tied, None)?;
    }
    Ok(())
}

/// The `ID`s of the shapes an ungroup leaves, in drawing order: each group's members in their order with the shape that stays in its place among them.
pub(super) fn ungrouped_ids(groups: &[(u32, ShapeRef)], counts: &[usize], members: &[(u32, ShapeRef)], stays: &[Option<Stay>]) -> Vec<u32> {
    let mut ids = Vec::with_capacity(members.len().saturating_add(groups.len()));
    let mut from = 0_usize;
    for (k, ((id, _), count)) in groups.iter().zip(counts).enumerate() {
        let upto = from.saturating_add(*count);
        let here = members.get(from..upto).unwrap_or_default();
        from = upto;
        let stay = stays.get(k).copied().flatten();
        if stay.is_some_and(|stay| stay.behind) {
            ids.push(*id);
        }
        ids.extend(here.iter().map(|(member, _)| *member));
        if stay.is_some_and(|stay| !stay.behind) {
            ids.push(*id);
        }
    }
    ids
}
