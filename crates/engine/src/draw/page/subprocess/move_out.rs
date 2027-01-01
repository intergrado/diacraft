//! Create from Selection: the selected shapes go to a page of their own, and one shape stays in their place that shows the page's name and leads there.
//!
//! What moves, what stays and what refuses is worked out first (`move_plan.rs`, `move_locks.rs`, `lanes.rs`). Then the page is made, the flowcharts of the shapes are copied there and the
//! shapes moved after them, all of it is shifted as one, and the shape left is made where they stood, with the connectors that led to them glued to it.

use std::collections::HashMap;

use diacraft_doc::{Document, Shape, ShapeRef, SheetRef};

use super::lanes::Lanes;
use super::move_locks::refuse_locked;
use super::move_plan::{LineCopy, MovePlan, plan_move};
use super::new_page::new_page;
use super::places::{StandInPlace, arrival, stand_in_place};
use super::stand_in::{StandInMaster, holders_of, join, make, master_for, name_and_link};
use super::takes::move_takes;
use crate::draw::clipboard::taken_by_copy;
use crate::draw::connectors::glue_end_as;
use crate::draw::page_fit::{carry_contents, fit_page};
use crate::draw::route::P;
use crate::draw::settle::settle;
use crate::draw::{EndGlue, Named, Problem, Reader, Which, container, page_stats, transfer_shapes};

/// What Create from Selection is asked for.
pub(crate) struct MoveOut<'a> {
    pub page: u32,
    pub ids: &'a [u32],
    /// The name of the page made, which is checked and free; `None` for that of an added page.
    pub name: Option<&'a str>,
    /// The master of the shape left, by its id or its name.
    pub master: Option<&'a str>,
    /// What the `ID`s given on the page and on the new one are above.
    pub above: [u32; 2],
    /// Whether a new shape follows the page's theme.
    pub follow: bool,
}

/// What Create from Selection did.
pub(crate) struct MovedOut {
    /// The shape left on the page.
    pub id: u32,
    /// The page made, and its name.
    pub target: u32,
    pub name: String,
    /// Each shape and connector moved, with its `ID` there.
    pub moved: Pairs,
    /// The ends glued to the shape left.
    pub reglued: Vec<(u32, Which)>,
    /// The selected connectors that stayed, and those of them with a copy on the new page.
    pub stayed: Vec<u32>,
    pub copied: Pairs,
    /// The frames of the flowcharts copied to the page made, in drawing order.
    pub lanes: Vec<u32>,
    pub notes: Vec<String>,
    /// The highest `ID` on the page and on the new one.
    pub highest: [u32; 2],
}

/// The shape left as it is worked out before anything moves.
struct Left {
    place: StandInPlace,
    holders: Vec<u32>,
    master: StandInMaster,
}

/// What came to the page made.
struct Carried {
    moved: Pairs,
    copied: Pairs,
    /// The frames of the flowcharts copied.
    lanes: Vec<u32>,
}

/// Shapes of the page, each with the `ID` it has on the new one.
type Pairs = Vec<(u32, u32)>;

/// Moves the shapes `asked` names to a page of their own and leaves one shape in their place. Refused in words when it cannot move all of them; the caller then drops `doc`.
pub(crate) fn move_out(doc: &mut Document, asked: &MoveOut<'_>) -> Result<MovedOut, Problem> {
    let page = asked.page;
    let plan = plan_move(doc, page, &move_takes(doc, page, asked.ids)?)?;
    // A connector that stays is no member of a container that goes: the container's move would take it along.
    container::untie_members(doc, page, &plan.ties)?;
    let goes = taken_by_copy(doc, page, &plan.named)?;
    refuse_locked(doc, page, &plan, &goes)?;
    let mut notes = Vec::new();
    let place = stand_in_place(doc, page, &plan)?;
    let holders = place.of.map(|of| holders_of(doc, page, &plan, of)).transpose()?.unwrap_or_default();
    let left = Left { place, holders, master: master_for(doc, &plan, asked.master, &mut notes)? };
    let lines = goes.iter().map(|(id, _)| *id).filter(|id| !plan.going.contains(id)).chain(plan.copies.iter().map(|line| line.id));
    let lanes = Lanes::of(doc, page, &plan, lines)?;
    let (target, name) = new_page(doc, page, asked.name)?;
    let carried = carry(doc, asked, &plan, (&goes, &lanes), target)?;
    let id = leave(doc, asked, &plan, &left, (target, &name), &mut notes)?;
    notes.extend(lanes.words(plan.shapes.len(), &name));
    let highest = [page, target].map(|page| page_stats(doc, page).map_or(0, |(highest, _)| highest));
    let reglued = plan.crossings.iter().map(|crossing| (crossing.line, crossing.which)).collect();
    Ok(MovedOut {
        id,
        target,
        name,
        moved: carried.moved,
        reglued,
        stayed: plan.stayed,
        copied: carried.copied,
        lanes: carried.lanes,
        notes,
        highest,
    })
}

/// Pairs the shapes `from`, in drawing order, with those a transfer made of them.
fn paired(from: &[(u32, ShapeRef)], made: &[u32]) -> Result<Pairs, Problem> {
    if from.len() != made.len() {
        return Err(Problem::failed("the shapes moved are not the ones that were to move"));
    }
    Ok(from.iter().map(|(id, _)| *id).zip(made.iter().copied()).collect())
}

/// Moves `goes` to page `target`, in front of the copies of the flowcharts it stood in (`lanes`) and with the copies of the selected connectors that stay, shifts all of it to its place there
/// and puts it into the lanes copied.
fn carry(
    doc: &mut Document,
    asked: &MoveOut<'_>,
    plan: &MovePlan,
    (goes, lanes): (&[(u32, ShapeRef)], &Lanes),
    target: u32,
) -> Result<Carried, Problem> {
    let shift = arrival(doc, asked.page, target, plan, &lanes.frames(doc, asked.page)?)?;
    let before = doc.clone();
    let [_, above] = asked.above;
    let parts = lanes.copy(doc, asked.page, target, above)?;
    let pasted = transfer_shapes(doc, asked.page, target, &plan.named, false, above)?;
    let moved = paired(goes, &pasted.ids)?;
    let mut copied = Vec::new();
    if !plan.copies.is_empty() {
        let ids = new_ids(&before, doc, goes, target, &moved);
        copied = copy_lines(doc, asked, &plan.copies, target, &ids)?;
    }
    shift_page(doc, target, shift)?;
    lanes.hold(doc, target, &parts, &moved.iter().chain(&copied).copied().collect())?;
    let mut made: Vec<u32> = parts.values().copied().chain(moved.iter().chain(&copied).map(|(_, to)| *to)).collect();
    made.sort_unstable();
    fit_page(doc, target, &made)?;
    Ok(Carried { moved, copied, lanes: lanes.made(&parts) })
}

/// The `ID` on page `target` of each shape of `goes` and of everything inside it, by the `ID` it had in `before`.
fn new_ids(before: &Document, doc: &Document, goes: &[(u32, ShapeRef)], target: u32, moved: &[(u32, u32)]) -> HashMap<u32, u32> {
    let made: HashMap<u32, &Shape> = doc.page(target).into_iter().flat_map(|page| page.shapes.iter()).map(|shape| (shape.id, &**shape)).collect();
    let mut ids = HashMap::new();
    let tops = goes.iter().zip(moved).filter_map(|((_, at), (_, to))| Some((&**before.shape(at)?, *made.get(to)?)));
    let mut work: Vec<(&Shape, &Shape)> = tops.collect();
    while let Some((was, is)) = work.pop() {
        ids.entry(was.id).or_insert(is.id);
        work.extend(was.children.iter().zip(is.children.iter()).map(|(was, is)| (&**was, &**is)));
    }
    ids
}

/// Copies the connectors `lines`, which stay, to page `target`: the ends that were on what moved are glued there as they were, by the `ID`s `ids` give, and the other ends are free. → each
/// with its `ID` there.
fn copy_lines(doc: &mut Document, asked: &MoveOut<'_>, lines: &[LineCopy], target: u32, ids: &HashMap<u32, u32>) -> Result<Pairs, Problem> {
    let named: Vec<u32> = lines.iter().map(|line| line.id).collect();
    let goes = taken_by_copy(doc, asked.page, &named)?;
    let pasted = transfer_shapes(doc, asked.page, target, &named, true, 0)?;
    let made: HashMap<u32, u32> = paired(&goes, &pasted.ids)?.into_iter().collect();
    let before = doc.clone();
    let mut copied = Vec::with_capacity(lines.len());
    for line in lines {
        let to = *made.get(&line.id).ok_or_else(|| Problem::failed("the copy of a connector is missing"))?;
        copied.push((line.id, to));
        for (which, glue) in &line.ends {
            let Some(on) = ids.get(&glue.shape()) else { continue };
            let glue = match *glue {
                EndGlue::Point { index, .. } => EndGlue::Point { shape: *on, index },
                EndGlue::Whole { .. } => EndGlue::Whole { shape: *on },
            };
            let at = end_place(doc, target, to, *which)?;
            glue_end_as(doc, target, to, *which, Some(glue), at)?;
        }
    }
    let touched: Vec<u32> = copied.iter().map(|(_, to)| *to).collect();
    settle(doc, &before, target, &touched, &[])?;
    Ok(copied)
}

/// Where the end `which` of the connector `id` of page `page` stands.
fn end_place(doc: &Document, page: u32, id: u32, which: Which) -> Result<P, Problem> {
    let sheet = SheetRef::Shape(Named::of(doc, page, [id])?.require(id)?);
    let reader = Reader::new(doc);
    Ok((reader.number(&sheet, which.x_cell()), reader.number(&sheet, which.y_cell())))
}

/// Shifts everything on page `page` by `by`, as one: the connectors keep their routes.
fn shift_page(doc: &mut Document, page: u32, by: P) -> Result<(), Problem> {
    carry_contents(doc, page, by, Vec::new())?;
    Ok(())
}

/// Makes the shape that stays in the place of what moved to the page `target` of that name, in what held it, and glues the connectors that led to what moved to it. → its `ID`.
fn leave(
    doc: &mut Document,
    asked: &MoveOut<'_>,
    plan: &MovePlan,
    left: &Left,
    (target, name): (u32, &str),
    notes: &mut Vec<String>,
) -> Result<u32, Problem> {
    let page = asked.page;
    let [above, _] = asked.above;
    let id = make(doc, page, left.master, left.place.middle, above, asked.follow)?;
    notes.extend(join(doc, page, id, &left.place, &left.holders)?);
    name_and_link(doc, page, id, target, name)?;
    let ends: Vec<(u32, Which)> = plan.crossings.iter().map(|crossing| (crossing.line, crossing.which)).collect();
    if !ends.is_empty() {
        let before = doc.clone();
        EndGlue::put_on_whole(doc, page, &ends, id)?;
        let touched: Vec<u32> = ends.iter().map(|(line, _)| *line).collect();
        settle(doc, &before, page, &touched, &[])?;
    }
    fit_page(doc, page, &[id])?;
    Ok(id)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/subprocess/move_out/tests.rs"]
mod tests;
