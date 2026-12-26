//! What a list of lanes or of phases does after an edit of its members: a move, a new order, a resize or a delete lays its structure out again, and where a line between
//! two phases is no longer where it was, the shapes take the phases they then lie in.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::super::membership::lane_ties;
use super::super::page::{Page, Rect, Unique};
use super::sized_parts::SizedParts;
use super::{
    Anchor, Dir, EPS, MAX_LIST_MEMBERS, Role, Screen, Structure, Trigger, direction, of_list, order_by_place, own_role, relayout, right_to_left,
    role, screen_of, strip_across, structure_of,
};
use crate::draw::shapes::resize_cells;
use crate::draw::{Problem, settle};

/// After shapes were moved: each list of lanes that holds one of them is put in the order of where its members lie, and laid out again. **Phases are never put in another order by a move**: those that
/// were moved without their flowchart go back to their boxes. A page with no list costs nothing.
pub(in crate::draw::container) fn after_move(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let found: Vec<(Structure, Vec<u32>, u32, Trigger)> = {
        let p = Page::read(doc, page)?;
        let mut found = Vec::new();
        for list in lists_of(&p, ids)? {
            let Some(s) = of_list(&p, list)? else { continue };
            if s.phases == Some(list) {
                // A move that takes the lanes along keeps where the lines are; phases that a move held are where they were, and nothing is laid out for them.
                let whole = s.frame.iter().chain([&s.lanes]).any(|part| ids.contains(part));
                if whole || p.list_members_of(s.lanes)?.iter().any(|lane| ids.contains(lane)) {
                    found.push((s, Vec::new(), list, Trigger::Lanes));
                } else if !phases_in_place(&p, &s, list)? {
                    found.push((s, Vec::new(), list, Trigger::Moved));
                }
                continue;
            }
            let Some(order) = order_by_place(&p, list)? else { continue };
            found.push((s, if order.now == order.wanted { Vec::new() } else { order.wanted }, list, Trigger::Lanes));
        }
        found
    };
    for (s, wanted, list, trigger) in found {
        if !wanted.is_empty() {
            super::super::swimlane::set_order(doc, page, list, &wanted)?;
        }
        relayout(doc, page, &s, trigger, Anchor::List)?;
    }
    Ok(())
}

/// Whether the phases of the list `list` lie where a layout leaves them: one after the other to the end of the lanes, each as deep as their list. A phase with no box counts as one that does.
fn phases_in_place(p: &Page<'_>, s: &Structure, list: u32) -> Result<bool, Problem> {
    let (Some(dir), Some(lanes), Some(all)) = (direction(p, s.lanes)?, screen_of(p, s.lanes)?, screen_of(p, list)?) else { return Ok(true) };
    let mirror = right_to_left(p, s, dir)?;
    let seen = |b: Screen| if mirror { b.mirrored() } else { b };
    // Along the lanes, then across them.
    let edges = |b: Screen| match dir {
        Dir::Down => ((b.l, b.r), (b.t, b.b)),
        Dir::Across => ((b.t, b.b), (b.l, b.r)),
    };
    let same = |a: f64, b: f64| (a - b).abs() <= EPS;
    let (_, (top, bottom)) = edges(seen(all));
    let mut end: Option<f64> = None;
    for id in p.list_members_of(list)?.iter().take(MAX_LIST_MEMBERS) {
        let Some(b) = screen_of(p, *id)? else { return Ok(true) };
        let ((near, far), (t, b)) = edges(seen(b));
        if end.is_some_and(|end| !same(end, near)) || !same(t, top) || !same(b, bottom) {
            return Ok(false);
        }
        end = Some(far);
    }
    Ok(end.is_none_or(|end| same(end, edges(seen(lanes)).0.1)))
}

/// After the members of the list `list` were put in another order: they are laid out in it, and what stands in a phase goes with it.
pub(in crate::draw::container) fn after_reorder(doc: &mut Document, page: u32, list: u32) -> Result<(), Problem> {
    let found = {
        let p = Page::read(doc, page)?;
        if direction(&p, list)?.is_some() { of_list(&p, list)? } else { None }
    };
    if let Some(s) = found {
        let trigger = if s.phases == Some(list) { Trigger::Order } else { Trigger::Lanes };
        lane_ties::relayout(doc, page, &s, trigger, Anchor::List)?;
    }
    Ok(())
}

/// After shapes were resized: a lane makes the lanes after it make room, a phase takes the phases behind it along, the list of lanes or the frame sets the length of the lanes. `before` is the
/// document before the resize, where the caller has it: of several phases sized at once the first one named decides, and the others get their boxes back from it.
pub(in crate::draw::container) fn after_resize(doc: &mut Document, page: u32, ids: &[u32], before: Option<&Document>) -> Result<(), Problem> {
    let (triggers, back) = {
        let p = Page::read(doc, page)?;
        let mut found: Vec<SizedParts> = Vec::new();
        let mut at: HashMap<u32, usize> = HashMap::new();
        for id in ids {
            let Some(next) = sized_part(&p, *id)? else { continue };
            // A structure is laid out once, for what changed in it.
            match at.get(&next.structure.lanes).copied().and_then(|n| found.get_mut(n)) {
                Some(known) => known.join(next),
                None => {
                    at.insert(next.structure.lanes, found.len());
                    found.push(next);
                }
            }
        }
        // The page before the resize is read for the phases alone.
        let was = before.filter(|_| found.iter().any(|sized| sized.phase().is_some())).map(|before| Page::read(before, page)).transpose()?;
        let mut triggers: Vec<(Structure, Trigger)> = Vec::with_capacity(found.len());
        let mut back: Vec<(u32, Rect)> = Vec::new();
        for sized in &found {
            let mut width = None;
            if let Some(was) = &was {
                if let Some(phase) = sized.phase() {
                    width = width_asked(&p, was, &sized.structure, phase)?;
                }
                for phase in sized.others() {
                    back.extend(was.bounds(*phase)?.map(|b| (*phase, b)));
                }
            }
            triggers.push((sized.structure, sized.trigger(width)));
        }
        (triggers, back)
    };
    put_back(doc, page, &back)?;
    for (s, trigger) in triggers {
        lane_ties::relayout(doc, page, &s, trigger, Anchor::Lanes)?;
    }
    Ok(())
}

/// Gives each of `boxes`, a phase and the box it had, that box again.
fn put_back(doc: &mut Document, page: u32, boxes: &[(u32, Rect)]) -> Result<(), Problem> {
    if boxes.is_empty() {
        return Ok(());
    }
    let before = doc.clone();
    for (id, b) in boxes {
        resize_cells(doc, page, *id, b.x0, b.y0, b.width(), b.height())?;
    }
    settle(doc, &before, page, &boxes.iter().map(|(id, _)| *id).collect::<Vec<u32>>(), &[])
}

/// What the resize of the shape `id` changed in the structure it is a part of; `None` for a shape that is no part of one, and for one whose size sets nothing.
fn sized_part(p: &Page<'_>, id: u32) -> Result<Option<SizedParts>, Problem> {
    if !p.has(id) {
        return Ok(None);
    }
    let kind = role(p, id)?;
    // A frame of a file is a container that holds the lists with room round them: resized by hand it is fitted as one, and the lanes keep their length.
    if matches!(kind, Role::Phases | Role::Other) || (kind == Role::Frame && own_role(p, id)?.is_none()) {
        return Ok(None);
    }
    let Some(structure) = structure_of(p, id)? else { return Ok(None) };
    let mut length = None;
    if matches!(kind, Role::Lanes | Role::Frame) {
        let (Some(dir), Some(b)) = (direction(p, structure.lanes)?, screen_of(p, id)?) else { return Ok(None) };
        // A pool's frame is its lanes and the strip of its name: the lanes are as long as the rest.
        length = Some(b.cross(dir) - if kind == Role::Frame { strip_across(p, id, dir)? } else { 0.0 });
    }
    let phases = if kind == Role::Phase { vec![id] } else { Vec::new() };
    Ok(Some(SizedParts { structure, lane: kind == Role::Lane, length, phases }))
}

/// The width that the phase `id` was given when both its edges along the lanes moved, as a width that is typed moves them; `None` where one edge was dragged. `was` is the page before the resize.
fn width_asked(p: &Page<'_>, was: &Page<'_>, s: &Structure, id: u32) -> Result<Option<f64>, Problem> {
    let (Some(dir), Some(before), Some(now)) = (direction(p, s.lanes)?, screen_of(was, id)?, screen_of(p, id)?) else { return Ok(None) };
    let edges = |b: Screen| match dir {
        Dir::Down => (b.l, b.r),
        Dir::Across => (b.t, b.b),
    };
    let ((a0, a1), (b0, b1)) = (edges(before), edges(now));
    Ok(((a0 - b0).abs() > EPS && (a1 - b1).abs() > EPS).then_some(b1 - b0))
}

/// After shapes were taken out of lists (a delete): each list among `lists` that DiaCraft lays out is laid out again, so that the lanes after the one that went close the gap, and what stood in a phase
/// that went takes the phase that grew over its place.
pub(in crate::draw::container) fn after_delete(doc: &mut Document, page: u32, lists: &[u32]) -> Result<(), Problem> {
    let found: Vec<Structure> = {
        let p = Page::read(doc, page)?;
        let mut found: Vec<Structure> = Vec::new();
        let mut seen: HashSet<u32> = HashSet::new();
        for list in lists {
            if !p.has(*list) || direction(&p, *list)?.is_none() {
                continue;
            }
            if let Some(s) = of_list(&p, *list)?
                && seen.insert(s.lanes)
            {
                found.push(s);
            }
        }
        found
    };
    for s in found {
        if s.phases.is_some_and(|phases| lists.contains(&phases)) {
            relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
            lane_ties::ties_after_lines(doc, page, &s)?;
        } else {
            lane_ties::relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
        }
    }
    Ok(())
}

/// The lists that hold the shapes `ids` and that DiaCraft lays out: what a delete lays out again after it.
pub(in crate::draw::container) fn holding_lists(page: &Page<'_>, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    lists_of(page, ids)
}

/// Whether the shape is a member of a list DiaCraft lays out: a membership step leaves it to the list (a lane is not made a member of the frame that holds its list).
pub(in crate::draw::container) fn is_laid(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    match page.list_of(id)? {
        Some(list) => Ok(direction(page, list)?.is_some()),
        None => Ok(false),
    }
}

/// The lists that the shapes `ids` are in, each once, among the lists DiaCraft lays out.
fn lists_of(page: &Page<'_>, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let mut out = Unique::new();
    for id in ids {
        if !page.has(*id) {
            continue;
        }
        if let Some(list) = page.list_of(*id)?
            && direction(page, list)?.is_some()
        {
            out.push(list);
        }
    }
    Ok(out.into_vec())
}
