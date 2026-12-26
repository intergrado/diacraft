//! Who is in which container: joining, leaving, the shapes a drop or a move puts in or takes out, and the ties kept on both sides. The rules
//! are in `docs/commands/containers.md` "Membership and what follows".
//!
//! A shape joins the innermost container whose box holds its middle, and a container joins another only when its whole box is inside. A shape in a lane
//! joins the list of lanes and its phase too ([`lane_ties`]). A connector glued to two shapes goes by them and not by its middle ([`flow_ties`]). Another list takes no member by this step: a classifier list takes its items by
//! `items::arrive`, which writes codes 2 and 5, never 1 and 4. A locked container and one on a locked layer take and lose no member; the shape goes where it
//! is moved, and the command notes each container on a locked layer it passed over ([`Page::pass_over`]).

pub(super) mod around;
pub(super) mod arrival;
pub(super) mod blocked;
pub(super) mod flow_ties;
pub(super) mod kept_out;
pub(super) mod lane_ties;
pub(super) mod named;
mod phase_lines;
pub(super) mod removal;

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::{CellAddr, Document, ShapeType};

use self::flow_ties::Glue;
use self::lane_ties::LaidLanes;
use super::lists::Role;
use super::page::{Page, Unique};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, MAX_TIE_MARKS, MEMBERS, ON_EDGE, Ties};
use crate::draw::{Problem, shape_mut};

/// The ties of the shapes a command changes, read once and written once.
#[derive(Default)]
pub(super) struct Graph {
    /// The ties of each shape touched, and the path of the shape.
    ties: HashMap<u32, (Vec<u32>, Ties)>,
    dirty: BTreeSet<u32>,
    /// The shapes a walk met whose `Relationships` is no list of ties: they hold no member and are in no container for it, and are not read again.
    odd: HashSet<u32>,
    /// The structures of the lanes the shapes lie in.
    laid: LaidLanes,
    /// What the ends of the page's lines are glued to, read when first asked.
    glue: Option<Glue>,
    /// The one-dimensional shapes that left a container: one that is in none after keeps the empty call of the containers it is in.
    left_lines: HashSet<u32>,
    /// The sub-process off whose edge the command took a shape, which does not take it back ([`Graph::come_off`]).
    came_off: Option<u32>,
}

/// What lies under a shape: where it belongs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Under {
    /// The innermost container that takes it.
    pub takes: Option<u32>,
    /// The lane it stands in, where that takes no member now: Lock Container, or a locked layer. `takes` is `None` then: what lies round the lane takes none of its shapes.
    pub shut_lane: Option<u32>,
    /// The innermost container on a locked layer that it is inside and would have joined.
    pub frozen: Option<u32>,
}

impl Graph {
    pub(super) fn new() -> Graph {
        Graph::default()
    }

    fn load(&mut self, page: &Page<'_>, id: u32) -> Result<&mut Ties, Problem> {
        if let Entry::Vacant(slot) = self.ties.entry(id) {
            let at = page.shape_ref(id).ok_or_else(|| Problem::failed(format!("page {} has no shape {id}", page.id)))?;
            slot.insert((at.path, page.ties(id)?));
        }
        self.ties.get_mut(&id).map(|(_, t)| t).ok_or_else(|| Problem::failed("a shape went away"))
    }

    /// The shapes next to `id` as this graph has the ties now: its members (`down`) or the containers it is in. A shape whose ties are no list has none, and each shape's ties are
    /// read once for the command, whatever the number of walks that meet it.
    fn near(&mut self, page: &Page<'_>, id: u32, down: bool) -> Result<Vec<u32>, Problem> {
        if self.odd.contains(&id) {
            return Ok(Vec::new());
        }
        if !self.ties.contains_key(&id) {
            let (Some(at), Some(ties)) = (page.shape_ref(id), page.plain_ties(id)?) else {
                self.odd.insert(id);
                return Ok(Vec::new());
            };
            self.ties.insert(id, (at.path, ties));
        }
        let Some((_, ties)) = self.ties.get(&id) else { return Ok(Vec::new()) };
        // What a shape holds, or what holds it, counts a list too (a lane is in its list, which is in the frame): a tie that would close a loop through one is refused too.
        let named: Vec<u32> = if down {
            [MEMBERS, LIST_MEMBERS].into_iter().flat_map(|code| ties.ids(code)).collect()
        } else {
            std::iter::once(IN_CONTAINER).chain(ON_EDGE).chain([IN_LIST]).flat_map(|code| ties.ids(code)).collect()
        };
        Ok(named.into_iter().filter(|other| *other != id && page.has(*other)).collect())
    }

    /// Walks from `from` down through the members, or up through the containers, each shape once and a step of the command's budget each: `stop` ends the walk when it is met. → whether
    /// `stop` was met, and every shape reached.
    fn walk(&mut self, page: &Page<'_>, from: u32, down: bool, stop: Option<u32>) -> Result<(bool, HashSet<u32>), Problem> {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut stack = vec![from];
        while let Some(next) = stack.pop() {
            for other in self.near(page, next, down)? {
                page.work.charge(1)?;
                if Some(other) == stop {
                    return Ok((true, seen));
                }
                if other != from && seen.insert(other) {
                    stack.push(other);
                }
            }
        }
        Ok((false, seen))
    }

    /// The shapes the container `id` holds, nested ones too, as this graph has them now: what the command changed and the page's ties for the rest (the container a
    /// shape joins is never among them).
    pub(super) fn contents(&mut self, page: &Page<'_>, id: u32) -> Result<HashSet<u32>, Problem> {
        Ok(self.walk(page, id, true, None)?.1)
    }

    /// Whether `member` holds `container`, itself or through the shapes it holds, as this graph has the ties now: by its members, or, for a container, by the containers that
    /// `container` is in (a file can hold one side of a tie without the other). A tie between them would make a loop.
    pub(super) fn would_loop(&mut self, page: &Page<'_>, container: u32, member: u32) -> Result<bool, Problem> {
        if container == member || self.walk(page, member, true, Some(container))?.0 {
            return Ok(true);
        }
        // Only a container is a shape that other shapes name as the container they are in: a walk up from `container` is needed for one alone.
        Ok(page.is_container(member) && self.walk(page, container, false, Some(member))?.0)
    }

    /// What the ends of the page's lines are glued to, read once.
    fn glue(&mut self, page: &Page<'_>) -> Result<&Glue, Problem> {
        if self.glue.is_none() {
            let rows = page.doc.page(page.id).map(|on| &on.connects);
            page.work.charge(rows.map_or(0, |rows| rows.len()) / 8 + 1)?;
            self.glue = Some(Glue::read(rows.into_iter().flat_map(|rows| rows.iter())));
        }
        Ok(self.glue.get_or_insert_default())
    }

    /// The ties of a shape as this graph has them now.
    pub(super) fn ties(&mut self, page: &Page<'_>, id: u32) -> Result<&Ties, Problem> {
        self.load(page, id).map(|t| &*t)
    }

    /// The containers the shape is in now, with what this graph has changed.
    pub(super) fn containers_of(&mut self, page: &Page<'_>, id: u32) -> Result<Vec<u32>, Problem> {
        let ties = self.load(page, id)?;
        let mut out = Unique::new();
        for code in std::iter::once(IN_CONTAINER).chain(ON_EDGE) {
            for c in ties.ids(code) {
                if c != id && page.has(c) {
                    out.push(c);
                }
            }
        }
        Ok(out.into_vec())
    }

    /// Makes `member` a member of `container`: the container lists it under 1, and it names the container under 4, and under the code of an edge too when `edge` says which. **A tie
    /// that would put a container inside what it holds is refused in words**, whichever command asks for it: membership stays a tree.
    pub(super) fn join(&mut self, page: &Page<'_>, container: u32, member: u32, edge: Option<usize>) -> Result<(), Problem> {
        if self.would_loop(page, container, member)? {
            return Err(holds_words(member, container));
        }
        let on_edge = edge.and_then(|e| ON_EDGE.get(e).copied());
        let c = self.load(page, container)?;
        let mut changed = c.add(MEMBERS, member);
        if !c.has_code(MEMBERS) {
            c.ensure(MEMBERS);
            changed = true;
        }
        if changed {
            self.dirty.insert(container);
        }
        let m = self.load(page, member)?;
        let mut changed = false;
        for other in ON_EDGE.into_iter().filter(|code| Some(*code) != on_edge) {
            changed |= m.remove(other, container);
        }
        for code in std::iter::once(IN_CONTAINER).chain(on_edge) {
            changed |= m.add(code, container);
        }
        if changed {
            self.dirty.insert(member);
        }
        Ok(())
    }

    /// Takes `member` out of the list `list`, on both sides.
    pub(super) fn list_leave(&mut self, page: &Page<'_>, list: u32, member: u32) -> Result<(), Problem> {
        // A call that the leaver empties goes with it, as after a delete.
        if self.load(page, list)?.remove(LIST_MEMBERS, member) {
            self.dirty.insert(list);
        }
        let m = self.load(page, member)?;
        if m.remove(IN_LIST, list) {
            self.dirty.insert(member);
        }
        Ok(())
    }

    /// Puts `member` in the list `list` at the place `at` of its order (the end when `None`), on both sides: the list names it under 2 and it names the list under 5 (a shape is in one list,
    /// so a list it was in no longer names it). **A tie that would put a list inside what it holds is refused in words**.
    pub(super) fn list_put(&mut self, page: &Page<'_>, list: u32, member: u32, at: Option<usize>) -> Result<(), Problem> {
        if self.would_loop(page, list, member)? {
            return Err(holds_words(member, list));
        }
        let was: Vec<u32> = self.load(page, member)?.ids(IN_LIST).into_iter().filter(|old| *old != list && page.has(*old)).collect();
        for old in was {
            self.list_leave(page, old, member)?;
        }
        let l = self.load(page, list)?;
        let mut order = l.ids(LIST_MEMBERS);
        order.retain(|m| *m != member);
        let place = at.map_or(order.len(), |a| a.min(order.len()));
        order.insert(place, member);
        if l.set_order(LIST_MEMBERS, &order) {
            self.dirty.insert(list);
        }
        let m = self.load(page, member)?;
        if m.set_order(IN_LIST, &[list]) {
            self.dirty.insert(member);
        }
        Ok(())
    }

    /// Puts the members of the list `list` in the order `order`, on the list's side (each member names its list as before).
    pub(super) fn list_order(&mut self, page: &Page<'_>, list: u32, order: &[u32]) -> Result<(), Problem> {
        let l = self.load(page, list)?;
        if l.set_order(LIST_MEMBERS, order) {
            self.dirty.insert(list);
        }
        Ok(())
    }

    /// Puts the members of `container` in the order `order`, on the container's side. A member it does not name is not added.
    pub(super) fn member_order(&mut self, page: &Page<'_>, container: u32, order: &[u32]) -> Result<(), Problem> {
        let c = self.load(page, container)?;
        let held: Vec<u32> = order.iter().copied().filter(|id| c.contains(MEMBERS, *id)).collect();
        if held.len() == c.ids(MEMBERS).len() && c.set_order(MEMBERS, &held) {
            self.dirty.insert(container);
        }
        Ok(())
    }

    /// Puts the containers that `member` names as those it is in in the order `order`, on the member's side.
    pub(super) fn holder_order(&mut self, page: &Page<'_>, member: u32, order: &[u32]) -> Result<(), Problem> {
        if self.load(page, member)?.set_order(IN_CONTAINER, order) {
            self.dirty.insert(member);
        }
        Ok(())
    }

    /// [`Graph::list_order`] for a command that does not name the list: one on a locked layer keeps its order, which is cells of its own.
    pub(super) fn list_order_unlocked(&mut self, page: &Page<'_>, list: u32, order: &[u32]) -> Result<(), Problem> {
        if page.list_members_of(list)? != order {
            crate::draw::layers::refuse_locked(page.doc, page.id, &[list])?;
        }
        self.list_order(page, list, order)
    }

    /// Takes `member` out of `container`, on both sides.
    pub(super) fn leave(&mut self, page: &Page<'_>, container: u32, member: u32) -> Result<(), Problem> {
        self.leave_many(page, container, &[member])
    }

    /// Takes `member` off the edge of `container`. Its middle is on the line still, so the container is passed over when the place of `member` is looked for.
    pub(super) fn come_off(&mut self, page: &Page<'_>, container: u32, member: u32) -> Result<(), Problem> {
        self.came_off = Some(container);
        self.leave(page, container, member)
    }

    /// Takes many shapes out of `container`, on both sides: the container's list once, and each shape's own.
    pub(super) fn leave_many(&mut self, page: &Page<'_>, container: u32, members: &[u32]) -> Result<(), Problem> {
        let set: HashSet<u32> = members.iter().copied().collect();
        let c = self.load(page, container)?;
        if c.remove_many(MEMBERS, &set) > 0 {
            self.dirty.insert(container);
        }
        for member in members {
            let m = self.load(page, *member)?;
            let mut changed = false;
            for code in std::iter::once(IN_CONTAINER).chain(ON_EDGE) {
                changed |= m.remove(code, container);
            }
            if changed {
                self.dirty.insert(*member);
                if page.sheet(*member).is_some_and(|sheet| page.reader.is_one_d(&sheet)) {
                    self.left_lines.insert(*member);
                }
            }
        }
        Ok(())
    }

    /// Writes the ties that changed. A shape left with no ties holds no `Relationships` cell of its own. A list that no formula can hold (the parser's node budget) is refused in
    /// words, and nothing is written.
    pub(super) fn write(self, doc: &mut Document, page: u32) -> Result<usize, Problem> {
        let Graph { mut ties, dirty, left_lines, .. } = self;
        let mut writes: Vec<(Vec<u32>, String)> = Vec::with_capacity(dirty.len());
        for id in &dirty {
            let Some((at, t)) = ties.get_mut(id) else { continue };
            // A call that a shape left empty goes, but a container's list of members stays, empty: it says the shape is a container.
            let kept: &[u32] = if left_lines.contains(id) { &[MEMBERS, IN_CONTAINER] } else { &[MEMBERS] };
            t.drop_emptied(kept);
            let source = t.print();
            if t.named() > MAX_TIE_MARKS || (source != "SUM()" && !diacraft_formula::parse(&source).is_parsed()) {
                return Err(Problem::failed(format!(
                    "shape {id} would name more shapes than a formula can hold ({MAX_TIE_MARKS} at most): it holds too many containers or members"
                )));
            }
            writes.push((at.clone(), source));
        }
        let mut written = 0_usize;
        for (at, source) in writes {
            let shape = shape_mut(doc, page, &at).ok_or_else(|| Problem::failed("a shape went away"))?;
            let mut counted = shape.counted_sheet();
            let old = counted.sheet.cell("Relationships").cloned();
            if source == "SUM()" {
                counted.remove_cell(&CellAddr::direct("Relationships"));
            } else {
                let mut cell = diacraft_doc::Cell::with_formula(&source, Some(diacraft_doc::Value::from_text("0")));
                cell.unit = old.and_then(|c| c.unit);
                counted.set_cell(&CellAddr::direct("Relationships"), cell).map_err(|e| Problem::failed(e.to_string()))?;
            }
            written += 1;
        }
        Ok(written)
    }
}

/// The refusal of a tie that would put a container inside what it holds.
pub(super) fn holds_words(member: u32, container: u32) -> Problem {
    Problem::bad(format!("shape {member} holds container {container}: a container is not put inside what it holds"))
}

/// The container that takes a shape: the innermost one it is inside ([`beneath`]). One on a locked layer that it would have joined is noted as passed over.
pub(super) fn underlying(page: &Page<'_>, graph: &mut Graph, id: u32, arriving: Option<&[u32]>) -> Result<Option<u32>, Problem> {
    let under = beneath(page, graph, id, arriving)?;
    if let Some(c) = under.frozen {
        page.pass_over(c);
    }
    Ok(under.takes)
}

/// The innermost container a shape is inside: the smallest box among the containers that take members and whose box has the middle of the shape's, never the shape itself or a
/// container the shape holds, never a locked one, and never one on a locked layer (which is told apart, `frozen`, when it would have been the one). None
/// when there is none, or the shape has no box. A container drawn later (in front) wins a tie. A spent budget is an error, and never "none".
///
/// `arriving` is the shape's containers when it has just been dropped, moved or pasted: a **container** then joins another only when its whole box is inside it, and stays in the
/// one it is in while its middle is. Any other shape, and the commands that name the container, go by the middle.
///
/// **What the shape holds is the graph's**: the ties the command has made so far count, not only the page's as it was read. A container put round
/// shapes holds them before the one it goes in is looked for, and a container that took another a moment earlier in the same command holds it (the page's read of the ties still
/// said it held nothing, so each was put in the other).
pub(super) fn beneath(page: &Page<'_>, graph: &mut Graph, id: u32, arriving: Option<&[u32]>) -> Result<Under, Problem> {
    let Some(me) = page.bounds(id)? else { return Ok(Under::default()) };
    let centre = me.centre();
    let held: HashSet<u32> = if page.is_container(id) { graph.contents(page, id)? } else { HashSet::new() };
    // Each container looked at is a step in eight, and what a container is is looked at once for the whole read.
    page.work.charge(page.containers.len() / 8 + 1)?;
    let mut best: Option<(f64, u32)> = None;
    // The innermost container on a locked layer the shape is inside, which it would have joined: passed over, and noted when it is no larger than the one it joins.
    let mut frozen: Option<(f64, u32)> = None;
    // The innermost lane that takes no member now.
    let mut shut: Option<(f64, u32)> = None;
    for c in &page.containers {
        if *c == id || held.contains(c) || graph.came_off == Some(*c) {
            continue;
        }
        let cand = page.candidate(*c)?;
        let locked = super::lock_shuts_out(page, *c, id)?;
        if !cand.takes || !cand.usable || (locked && cand.role != Role::Lane) {
            continue;
        }
        let Some(b) = cand.rect else { continue };
        let strict = arriving.is_some_and(|now| page.is_container(id) && !now.contains(c));
        if !(if strict { b.holds(&me) } else { b.contains(centre) }) {
            continue;
        }
        // A container that requires a category the shape lacks, or excludes one it has, is passed over for the one under it.
        if !page.admits(*c, id)? {
            continue;
        }
        let area = b.area();
        let inner = |slot: &mut Option<(f64, u32)>| {
            if slot.is_none_or(|(a, _)| area <= a) {
                *slot = Some((area, *c));
            }
        };
        if cand.role == Role::Lane && (locked || cand.on_locked_layer) {
            inner(&mut shut);
        }
        if cand.on_locked_layer && !locked {
            inner(&mut frozen);
        } else if !locked {
            inner(&mut best);
        }
    }
    let innermost = |slot: Option<(f64, u32)>| slot.filter(|(area, _)| best.is_none_or(|(a, _)| *area <= a)).map(|(_, c)| c);
    let (frozen, shut_lane) = (innermost(frozen), innermost(shut));
    // A container that is in the shape by the other side of its ties (a file can hold one side of a tie and not the other) is not one to go into either.
    let takes = match best.filter(|_| shut_lane.is_none()) {
        Some((_, c)) if !graph.would_loop(page, c, id)? => Some(c),
        _ => None,
    };
    Ok(Under { takes, shut_lane, frozen })
}

/// Whether a shape takes part in membership: not a guide.
fn is_candidate(page: &Page<'_>, id: u32) -> bool {
    page.doc.page(page.id).and_then(|p| p.shapes.get(page.at(id)?)).is_some_and(|s| s.kind != ShapeType::Guide)
}

/// A shape that a lock keeps in the container `holder`: while it is inside, the container is sized for it as its setting says (one on a locked layer is passed over by the fit, and noted). A locked
/// container that the shape has been moved out of stays as it is, and one on a locked layer is noted.
fn keep_in(page: &Page<'_>, holder: u32, id: u32, affected: &mut Unique) -> Result<(), Problem> {
    let inside = match (page.bounds(id)?, page.candidate(holder)?.rect) {
        (Some(me), Some(b)) => b.contains(me.centre()),
        _ => true,
    };
    if inside {
        affected.push(holder);
    } else if page.on_locked_layer(holder)? {
        page.pass_over(holder);
    }
    Ok(())
}

/// The containers among `now` that keep the shape `id`, wherever it goes: a locked one (Lock Container) and one on a locked layer lose no member. `None` when the ties of one of `now` are no list,
/// so that the shape stays in all of them.
fn kept_in(page: &Page<'_>, now: &[u32], id: u32) -> Result<Option<Vec<u32>>, Problem> {
    let mut kept = Vec::new();
    for c in now {
        let cand = page.candidate(*c)?;
        if !cand.usable {
            return Ok(None);
        }
        if cand.on_locked_layer || super::lock_holds(page, *c, id)? {
            kept.push(*c);
        }
    }
    Ok(Some(kept))
}

/// What a move, a drop or a paste of `ids` does to membership: each shape that is still inside its container stays; one whose middle left its container leaves, and one inside
/// another joins it, and a shape in a lane takes the three ties of its place. A shape that moves with its container (the container is among the shapes moved)
/// is left alone, and so is one whose ties, or those of its containers, are no list. **A locked container and one on a locked layer keep their member**, inside them or not, and it
/// takes no other in their place. → the containers whose members changed, so that the caller fits them.
pub(super) fn arrive(page: &Page<'_>, graph: &mut Graph, ids: &[u32], still: &HashSet<u32>) -> Result<Vec<u32>, Problem> {
    let moved: HashSet<u32> = ids.iter().copied().collect();
    let mut affected = Unique::new();
    for id in ids {
        // A shape the move left where it was (`still`) keeps the containers it had.
        if still.contains(id) || !page.has(*id) || !is_candidate(page, *id) || !page.usable(*id)? {
            continue;
        }
        // A connector glued to two shapes is in what holds both, wherever its middle lies: the step after the edit sees to it (`flow_ties::follow_flows`).
        if flow_ties::both_shapes(page, graph, *id)?.is_some() {
            continue;
        }
        // A member of a list DiaCraft lays out is in its place by the list: it is not made a member of the frame that holds the list (`lists::after_move`).
        if super::lists::is_laid(page, *id)? {
            continue;
        }
        let now = graph.containers_of(page, *id)?;
        // It moves rigidly with its container, which was moved as well: nothing changes between them.
        if lane_ties::goes_with_one(page, &now, &moved)? {
            continue;
        }
        let Some(kept) = kept_in(page, &now, *id)? else { continue };
        if super::on_edge::stays(page, graph, *id, &now)? {
            continue;
        }
        if lane_ties::all_of_lanes(page, &kept)? {
            let under = beneath(page, graph, *id, Some(&now))?;
            if let Some(c) = under.frozen.filter(|c| !now.contains(c)) {
                page.pass_over(c);
            }
            lane_ties::settle(page, graph, *id, (&now, &kept), &under, &mut affected)?;
            continue;
        }
        // Its containers are as they were, and the ones it is still inside, and the ones no lock keeps it in, are sized for it.
        let mut frozen = false;
        for c in &kept {
            frozen |= page.candidate(*c)?.on_locked_layer;
        }
        for c in &now {
            if frozen || kept.contains(c) {
                keep_in(page, *c, *id, &mut affected)?;
            } else {
                affected.push(*c);
            }
        }
    }
    Ok(affected.into_vec())
}
