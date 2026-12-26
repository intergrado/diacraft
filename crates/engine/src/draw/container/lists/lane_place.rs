//! Where a dragged lane will land (to -6, `docs/commands/containers.md` "Swimlanes"): the lists that hold a dragged lane are read once for a
//! drag, and each place of the pointer is then arithmetic on their boxes, in the order the release makes ([`ordered`]).

use std::collections::HashSet;

use diacraft_doc::Document;
use diacraft_sort::SharedSort as _;

use super::{Dir, EPS, MAX_LIST_MEMBERS, MIN_INCHES, Screen, direction, list_says_right_to_left, of_list, screen_of, too_many, turned};
use crate::draw::container::glued_at_both_ends;
use crate::draw::container::items::{ListPlace, move_guarded};
use crate::draw::container::page::{Page, Rect};
use crate::draw::layers::has_locked_layer;
use crate::draw::move_lock::{MoveLock, phases_held};
use crate::draw::{Problem, page_index};

/// Where the dragged lanes of a page will land: what a drag reads once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaneDrag {
    lists: Vec<LaneList>,
    /// Whether a `GUARD` holds the pin of a shape that moves, so that the release refuses the whole move.
    refused: bool,
}

/// A list of lanes that holds a dragged lane, in paper inches, along the way it runs: seen in a mirror when it reads from the right.
#[derive(Clone, Debug, PartialEq)]
struct LaneList {
    id: u32,
    dir: Dir,
    backwards: bool,
    /// The list's box on the page.
    rect: Rect,
    /// Where its first lane begins, along the way.
    origin: f64,
    lanes: Vec<Lane>,
}

/// A lane of a list, in the order the list has it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lane {
    id: u32,
    /// Its near and far edges along the way the list runs.
    near: f64,
    far: f64,
    /// The locks of a lane that is dragged; `None` for one that stands.
    lock: Option<MoveLock>,
    /// Whether the release is refused if this lane has to be written: a `GUARD` holds its pin, or it or a shape it holds is on a locked layer.
    stuck: bool,
    /// Whether the layout sizes or shifts it across the list, whatever the order is.
    refit: bool,
}

/// The members of a list in the order they have and in the order their middles lie.
pub(super) struct Order {
    pub now: Vec<u32>,
    pub wanted: Vec<u32>,
}

impl LaneDrag {
    /// Whether no list of lanes is dragged from: no place of the pointer has a bar.
    pub fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// The bars of a drag that has gone `delta` (paper inches, y up): one for each place at which a dragged lane lands and did not stand (
    /// -3 and -5). None where the release leaves the order as it is, and none where the release is refused. It reads no page.
    pub fn places_at(&self, delta: (f64, f64)) -> Vec<ListPlace> {
        let mut places: Vec<ListPlace> = Vec::new();
        if self.refused || !(delta.0.is_finite() && delta.1.is_finite()) {
            return places;
        }
        for list in &self.lists {
            // One lane that cannot go where the new order puts it refuses the whole move.
            if !add_places(list, delta, &mut places) {
                return Vec::new();
            }
        }
        places
    }
}

/// What a drag of the shapes `moving` of page `page` (what the move carries) asks of its lists of lanes (and -6). A list of phases is left
/// out, for a phase keeps its place; so is a list that moves itself, and one the layout leaves alone: no direction, a turned lane, one with no box, more
/// than [`MAX_LIST_MEMBERS`] members.
pub fn lane_drag(doc: &Document, page: u32, moving: &[u32]) -> Result<LaneDrag, Problem> {
    let mut out = LaneDrag::default();
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(out);
    }
    let p = Page::read(doc, page)?;
    let glued = has_locked_layer(doc, page).then(|| glued_at_both_ends(doc, page));
    let named: HashSet<u32> = moving.iter().copied().collect();
    let mut seen: HashSet<u32> = HashSet::new();
    // A phase named without its flowchart keeps its place, so that a `GUARD` on it refuses nothing.
    let phases = phases_held(doc, page, moving);
    for id in moving {
        p.work.charge(2)?;
        let Some(sheet) = p.sheet(*id) else { continue };
        let lock = if phases.contains(id) { MoveLock::BOTH } else { MoveLock::of(&p.reader, &sheet) };
        out.refused |= move_guarded(&p.reader, &sheet, lock);
        let Some(list) = p.list_of(*id)? else { continue };
        if seen.insert(list)
            && !moves_with(&p, list, &named)?
            && let Some(found) = read_list(&p, list, &named, glued.as_ref())?
        {
            out.lists.push(found);
        }
    }
    Ok(out)
}

/// Puts `placed`, each the middle of a member along the way its list runs, its place now and its `ID`, in the order of the middles; two equal middles keep
/// the order they have. **The one sort of the release and of the drag**, so that the bar and the release cannot differ.
pub(super) fn ordered(placed: &mut [(f64, usize, u32)]) {
    placed.shared_sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
}

/// The members of the list `list` in the order their middles lie along the way the list runs (the order they have now settles a tie): where a lane was let go
/// decides its place. `None` when the list is not one DiaCraft lays out, or a member has no box.
pub(super) fn order_by_place(page: &Page<'_>, list: u32) -> Result<Option<Order>, Problem> {
    let Some(dir) = direction(page, list)? else { return Ok(None) };
    let members = page.list_members_of(list)?;
    if members.len() > MAX_LIST_MEMBERS {
        return Err(too_many(list, members.len()));
    }
    // A list that runs across a flowchart from right to left has its first member at the right.
    let backwards = dir == Dir::Across && list_says_right_to_left(page, list)? == Some(true);
    let mut placed: Vec<(f64, usize, u32)> = Vec::with_capacity(members.len());
    for (n, id) in members.iter().enumerate() {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(None) };
        placed.push((if backwards { -b.middle(dir) } else { b.middle(dir) }, n, *id));
    }
    ordered(&mut placed);
    Ok(Some(Order { now: members, wanted: placed.into_iter().map(|(_, _, id)| id).collect() }))
}

/// Whether the list `list` moves itself: it, or a container that holds it at any depth, is among the shapes `moved`.
fn moves_with(page: &Page<'_>, list: u32, moved: &HashSet<u32>) -> Result<bool, Problem> {
    let mut seen: HashSet<u32> = HashSet::new();
    let mut next = vec![list];
    while let Some(id) = next.pop() {
        page.work.charge(1)?;
        if moved.contains(&id) {
            return Ok(true);
        }
        next.extend(page.containers_of(id)?.into_iter().filter(|holder| seen.insert(*holder)));
    }
    Ok(false)
}

/// What a drag needs of the list `list`, when it is a list of lanes that a layout lays out. `named` are the shapes that move, and `glued` is what [`is_stuck`] asks.
fn read_list(page: &Page<'_>, list: u32, named: &HashSet<u32>, glued: Option<&HashSet<u32>>) -> Result<Option<LaneList>, Problem> {
    let Some(dir) = direction(page, list)? else { return Ok(None) };
    if of_list(page, list)?.is_none_or(|structure| structure.lanes != list) {
        return Ok(None);
    }
    let ids = page.list_members_of(list)?;
    if ids.len() > MAX_LIST_MEMBERS {
        return Ok(None);
    }
    let backwards = dir == Dir::Across && list_says_right_to_left(page, list)? == Some(true);
    let seen = |b: Screen| if backwards { b.mirrored() } else { b };
    let k = if page.k.is_finite() && page.k > 0.0 { page.k } else { 1.0 };
    let (Some(box_now), Some(whole)) = (page.bounds(list)?, screen_of(page, list)?.map(seen)) else { return Ok(None) };
    let mut boxes: Vec<(u32, Screen)> = Vec::with_capacity(ids.len());
    for id in &ids {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(None) };
        if turned(page, *id) {
            return Ok(None);
        }
        boxes.push((*id, seen(b)));
    }
    let least = MIN_INCHES * k;
    let longest = boxes.iter().map(|(_, b)| b.cross(dir)).fold(least, f64::max);
    // Where the list's box begins: along the way its lanes lie, and across it.
    let (origin, side) = match dir {
        Dir::Down => (whole.t, whole.l),
        Dir::Across => (whole.l, whole.t),
    };
    let mut lanes = Vec::with_capacity(boxes.len());
    for (id, b) in boxes {
        let (near, far, across) = match dir {
            Dir::Down => (b.t, b.b, b.l),
            Dir::Across => (b.l, b.r, b.t),
        };
        let lock = if named.contains(&id) { page.sheet(id).map(|s| MoveLock::of(&page.reader, &s)) } else { None };
        let refit = (b.cross(dir) - longest).abs() > EPS || (across - side).abs() > EPS || far - near < least - EPS;
        lanes.push(Lane { id, near: near / k, far: far / k, lock, stuck: is_stuck(page, id, glued)?, refit });
    }
    let rect = Rect { x0: box_now.x0 / k, y0: box_now.y0 / k, x1: box_now.x1 / k, y1: box_now.y1 / k };
    Ok(Some(LaneList { id: list, dir, backwards, rect, origin: origin / k, lanes }))
}

/// Whether the release is refused if the lane `id` has to be written: a `GUARD` holds its pin, or it or a shape it holds is on a locked layer.
/// `glued` are the connectors glued at both ends, which go with their shapes and refuse nothing, and `None` on a page with no locked layer.
fn is_stuck(page: &Page<'_>, id: u32, glued: Option<&HashSet<u32>>) -> Result<bool, Problem> {
    let Some(sheet) = page.sheet(id) else { return Ok(false) };
    if move_guarded(&page.reader, &sheet, MoveLock::NONE) {
        return Ok(true);
    }
    let Some(glued) = glued else { return Ok(false) };
    for held in std::iter::once(id).chain(page.contents(&[id])?) {
        if !glued.contains(&held) && page.on_locked_layer(held)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Adds to `places` the places of `list` for a drag by `delta`. → `false` where the release is refused.
fn add_places(list: &LaneList, delta: (f64, f64), places: &mut Vec<ListPlace>) -> bool {
    let mut placed: Vec<(f64, usize, u32)> =
        list.lanes.iter().enumerate().map(|(n, lane)| (lane.near.midpoint(lane.far) + shift(list, lane, delta), n, lane.id)).collect();
    ordered(&mut placed);
    let mut at = list.origin;
    // The standing lanes before the lane looked at, in the new order.
    let mut standing_before = 0;
    for &(_, n, _) in &placed {
        let Some(lane) = list.lanes.get(n) else { continue };
        let carried = lane.lock.is_some_and(|lock| lock.hold(delta).0 != (0.0, 0.0));
        if lane.stuck && (carried || lane.refit || (at - lane.near).abs() > EPS) {
            return false;
        }
        if lane.lock.is_none() {
            standing_before += 1;
        } else if list.lanes.iter().take(n).filter(|other| other.lock.is_none()).count() != standing_before
            && let Some(place) = place_after(list, standing_before)
            && !places.contains(&place)
        {
            places.push(place);
        }
        at += (lane.far - lane.near).max(MIN_INCHES);
    }
    true
}

/// How far along the way of `list` a drag by `delta` takes `lane`: nothing for a lane that stands, and for one that is dragged what its locks let through.
fn shift(list: &LaneList, lane: &Lane, delta: (f64, f64)) -> f64 {
    let Some(lock) = lane.lock else { return 0.0 };
    let (dx, dy) = lock.hold(delta).0;
    match list.dir {
        Dir::Down => -dy,
        Dir::Across if list.backwards => -dx,
        Dir::Across => dx,
    }
}

/// The place after `at` standing lanes, with its bar: on the far edge of the standing lane before it, else on the near edge of the first,
/// over the whole width of the list's box. `None` for a list with no standing lane.
fn place_after(list: &LaneList, at: usize) -> Option<ListPlace> {
    let mut standing = list.lanes.iter().filter(|lane| lane.lock.is_none());
    let edge = match at.checked_sub(1) {
        Some(before) => standing.nth(before)?.far,
        None => standing.next()?.near,
    };
    let r = list.rect;
    let bar = match list.dir {
        Dir::Down => ((r.x0, -edge), (r.x1, -edge)),
        Dir::Across => {
            let x = if list.backwards { -edge } else { edge };
            ((x, r.y0), (x, r.y1))
        }
    };
    Some(ListPlace { list: list.id, at, bar })
}
