//! The ties of a shape in a lane (`docs/commands/containers.md` "The three ties of a shape in a lane"): it names its lane, the list of
//! lanes and the phase it lies in as its containers (code 4), and each of them names it as a member (code 1). A shape inside a container that stands in a lane
//! names that container alone.
//!
//! * [`settle`] gives a shape that arrives the ties of its place, and [`by_place`] the shapes that a group was made of or taken apart into.
//! * [`relayout`] lays a structure out and [`ties_after_lines`] gives its shapes the phases they then lie in: a line between two phases moves no shape's tie by itself.
//! * The lane lays a shape out: the list of lanes and the phase only name it ([`names_only`], [`leave_to_lanes`]), so that it is moved, copied, deleted and counted once.
//!
//! Each tie is worked out by itself. One that a lock keeps (Lock Container, a locked layer) stays, and no other takes its place.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_doc::Document;

use super::phase_lines::PhaseLines;
use super::{Graph, Under, arrive, flow_ties, keep_in};
use crate::draw::Problem;
use crate::draw::container::lists::{self, Anchor, Role, Structure, Trigger, structure_of};
use crate::draw::container::page::{Page, Unique};
use crate::draw::ties::{IN_CONTAINER, MAX_TIE_MARKS};

/// Which of a shape's containers one is: a shape in a lane has one of each at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// The container that lays the shape out: a lane, or any other container.
    Holder,
    /// The list of lanes.
    List,
    Phase,
}

/// The structure a lane is in, and its phases as they lie.
struct Laid {
    structure: Structure,
    lines: Option<PhaseLines>,
}

/// The structures that a command has asked about, by the lane or the list it asked for, each read once.
#[derive(Default)]
pub(super) struct LaidLanes(HashMap<u32, Option<Rc<Laid>>>);

impl LaidLanes {
    /// The structure that the lane or the list `part` is in; `None` for a shape that is no part of one.
    fn of(&mut self, page: &Page<'_>, part: u32) -> Result<Option<Rc<Laid>>, Problem> {
        if let Some(known) = self.0.get(&part) {
            return Ok(known.clone());
        }
        let found = match structure_of(page, part)? {
            Some(structure) => Some(Rc::new(Laid { lines: PhaseLines::read(page, &structure)?, structure })),
            None => None,
        };
        self.0.insert(part, found.clone());
        Ok(found)
    }
}

/// Which of a shape's containers `holder` is.
fn place_of(page: &Page<'_>, holder: u32) -> Result<Place, Problem> {
    Ok(match page.candidate(holder)?.role {
        Role::Lanes => Place::List,
        Role::Phase => Place::Phase,
        _ => Place::Holder,
    })
}

/// Whether the container `holder` only names the shapes it holds, as a list of lanes and a phase do: the lane lays them out, and it is neither sized to them nor laid out again for them.
pub(in crate::draw::container) fn names_only(page: &Page<'_>, holder: u32) -> Result<bool, Problem> {
    Ok(place_of(page, holder)? != Place::Holder)
}

/// Whether each of `holders` is a lane, a list of lanes or a phase.
pub(in crate::draw::container) fn all_of_lanes(page: &Page<'_>, holders: &[u32]) -> Result<bool, Problem> {
    for holder in holders {
        if !matches!(page.candidate(*holder)?.role, Role::Lane | Role::Lanes | Role::Phase) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether one of `holders` is among the shapes `moved`, so that a shape in them goes where it goes. A phase takes nothing along: what stands in it goes by its lane, or by its place.
pub(super) fn goes_with_one(page: &Page<'_>, holders: &[u32], moved: &HashSet<u32>) -> Result<bool, Problem> {
    for holder in holders.iter().filter(|holder| moved.contains(holder)) {
        if page.candidate(*holder)?.role != Role::Phase {
            return Ok(true);
        }
    }
    Ok(false)
}

// ---- a shape that arrives ---------------------------------------------------------------------------------------------------------------------------------------

/// Whether the list of lanes or the phase `holder` takes the shape `id` beside its lane, or holds it already: not under Lock Container, not on a locked layer (which is noted),
/// and not when its ties are no list, name as many shapes as a formula can, or would close a loop.
pub(super) fn takes(page: &Page<'_>, graph: &mut Graph, holder: u32, id: u32) -> Result<bool, Problem> {
    let cand = page.candidate(holder)?;
    if !cand.usable {
        return Ok(false);
    }
    if graph.ties(page, id)?.contains(IN_CONTAINER, holder) {
        return Ok(true);
    }
    if cand.on_locked_layer {
        page.pass_over(holder);
    }
    if cand.locked || cand.on_locked_layer || graph.ties(page, holder)?.named() >= MAX_TIE_MARKS {
        return Ok(false);
    }
    Ok(!graph.would_loop(page, holder, id)?)
}

/// The containers that the shape `id` is to name where it lies over `under`: the innermost one that takes it, and where that is a lane, or a lane that takes no member now lies there, the list of lanes
/// and the phase that holds the shape's middle.
pub(in crate::draw::container) fn wanted(page: &Page<'_>, graph: &mut Graph, id: u32, under: &Under) -> Result<Vec<u32>, Problem> {
    let mut out: Vec<u32> = under.takes.into_iter().collect();
    let lane = match (under.shut_lane, under.takes) {
        (Some(lane), _) => lane,
        (None, Some(holder)) if page.candidate(holder)?.role == Role::Lane => holder,
        _ => return Ok(out),
    };
    let Some(laid) = graph.laid.of(page, lane)? else { return Ok(out) };
    if takes(page, graph, laid.structure.lanes, id)? {
        out.push(laid.structure.lanes);
    }
    if let (Some(lines), Some(b)) = (&laid.lines, page.bounds(id)?)
        && let Some(phase) = lines.phase_of(b)
        && takes(page, graph, phase, id)?
    {
        out.push(phase);
    }
    Ok(out)
}

/// Gives the shape `id`, which is in the containers `now`, the containers of its place, `under`. The ties `kept`, which a lock keeps, stay, and no other takes the place of one: a shape moved out of a
/// locked lane names that lane still, and not the lane it is in. The containers to be sized are added to `affected`.
pub(super) fn settle(
    page: &Page<'_>,
    graph: &mut Graph,
    id: u32,
    (now, kept): (&[u32], &[u32]),
    under: &Under,
    affected: &mut Unique,
) -> Result<(), Problem> {
    let mut held = Vec::with_capacity(kept.len());
    for holder in kept {
        held.push(place_of(page, *holder)?);
    }
    let mut want = Vec::with_capacity(3);
    for holder in wanted(page, graph, id, under)? {
        if !kept.contains(&holder) && !held.contains(&place_of(page, holder)?) {
            want.push(holder);
        }
    }
    for holder in now {
        if kept.contains(holder) {
            keep_in(page, *holder, id, affected)?;
        } else if !want.contains(holder) {
            graph.leave(page, *holder, id)?;
            if !names_only(page, *holder)? {
                affected.push(*holder);
            }
        }
    }
    for holder in &want {
        // Where an edge-attached shape was moved by hand, it is a plain member again.
        let ties = graph.ties(page, id)?;
        if !ties.contains(IN_CONTAINER, *holder) || ties.ids_on_edge(*holder) {
            graph.join(page, *holder, id, None)?;
        }
        if !names_only(page, *holder)? {
            affected.push(*holder);
        }
    }
    in_order(page, graph, id)
}

/// Puts the containers that the shape `id` names in order: the one that lays it out, the list of lanes, the phase. So the first one named is its lane, whichever tie came last. A shape in no lane keeps
/// the order it has.
pub(in crate::draw::container) fn in_order(page: &Page<'_>, graph: &mut Graph, id: u32) -> Result<(), Problem> {
    let named = graph.ties(page, id)?.ids(IN_CONTAINER);
    let mut placed = Vec::with_capacity(named.len());
    for holder in named {
        placed.push((place_of(page, holder)?, holder));
    }
    if placed.iter().all(|(place, _)| *place == Place::Holder) {
        return Ok(());
    }
    let order: Vec<u32> = [Place::Holder, Place::List, Place::Phase]
        .into_iter()
        .flat_map(|place| placed.iter().filter(move |(of, _)| *of == place).map(|(_, holder)| *holder))
        .collect();
    graph.holder_order(page, id, &order)
}

/// Gives each of the shapes `ids` that a lane, a list of lanes or a phase holds the ties of its place: a group made of shapes of a lane, and the shapes of a group that stood in one, which may lie in
/// another lane or phase than the ones whose place they took. Nothing is moved or sized.
pub(in crate::draw::container) fn by_place(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        let mut in_lanes = Vec::with_capacity(ids.len());
        for id in ids {
            for holder in p.containers_of(*id)? {
                if all_of_lanes(&p, &[holder])? {
                    in_lanes.push(*id);
                    break;
                }
            }
        }
        if in_lanes.is_empty() {
            return Ok(());
        }
        arrive(&p, &mut graph, &in_lanes, &HashSet::new())?;
        graph
    };
    graph.write(doc, page)?;
    Ok(())
}

/// The containers that the shape `id` goes into when the container that holds it is taken away and stands in `holders`: the first of them, and where they are a lane, a list of lanes and a phase, the
/// first two of these and the phase that the shape lies in itself.
pub(in crate::draw::container) fn heirs(page: &Page<'_>, graph: &mut Graph, holders: &[u32], id: u32) -> Result<Vec<u32>, Problem> {
    let Some(first) = holders.first().copied() else { return Ok(Vec::new()) };
    if !all_of_lanes(page, &[first])? {
        return Ok(vec![first]);
    }
    let mut out = Vec::with_capacity(3);
    let mut laid = None;
    for holder in holders {
        if matches!(page.candidate(*holder)?.role, Role::Lane | Role::Lanes) {
            out.push(*holder);
            laid = laid.or(graph.laid.of(page, *holder)?);
        }
    }
    if let (Some(lines), Some(b)) = (laid.as_ref().and_then(|laid| laid.lines.as_ref()), page.bounds(id)?)
        && let Some(phase) = lines.phase_of(b)
        && takes(page, graph, phase, id)?
    {
        out.push(phase);
    }
    Ok(out)
}

/// Takes the shapes `members` out of the list of lanes and the phases of the lane `lane`, which is taken away and leaves them where they are: they are in no lane any more.
pub(in crate::draw::container) fn leave_with_lane(page: &Page<'_>, graph: &mut Graph, lane: u32, members: &[u32]) -> Result<(), Problem> {
    if page.candidate(lane)?.role != Role::Lane {
        return Ok(());
    }
    for member in members {
        for holder in graph.containers_of(page, *member)? {
            if names_only(page, holder)? {
                graph.leave(page, holder, *member)?;
            }
        }
    }
    Ok(())
}

// ---- the lines between the phases -------------------------------------------------------------------------------------------------------------------------------

/// Lays the structure `s` out for `trigger` and gives its shapes the phases they lie in ([`ties_after_lines`]) where a phase was sized or moved to another place, or where the layout itself moved a line.
/// → whether the layout changed anything.
pub(in crate::draw::container) fn relayout(doc: &mut Document, page: u32, s: &Structure, trigger: Trigger, anchor: Anchor) -> Result<bool, Problem> {
    let asked = matches!(trigger, Trigger::Phase { .. } | Trigger::Order);
    let was = if asked { None } else { lines_of(doc, page, s)? };
    let changed = lists::relayout(doc, page, s, trigger, anchor)?;
    let moved = match &was {
        Some(was) => lines_of(doc, page, s)?.is_none_or(|now| !now.begin_as(was)),
        None => asked,
    };
    if moved {
        ties_after_lines(doc, page, s)?;
    }
    Ok(changed)
}

/// The phases of the structure `s` as they lie on the page.
fn lines_of(doc: &Document, page: u32, s: &Structure) -> Result<Option<PhaseLines>, Problem> {
    if s.phases.is_none() {
        return Ok(None);
    }
    PhaseLines::read(&Page::read(doc, page)?, s)
}

/// After a line between two phases of the structure `s` moved, a Separator was put in or a phase went: every shape of the structure whose middle lies in another phase than the one it names takes that
/// phase's tie in place of the old one. **No shape is moved, and a tie that is right is not written.** A shape on a locked layer keeps its ties, and a shape of an older drawing
/// that is given a phase is named by the list of lanes too. The shapes are read once, and the reads are charged.
pub(in crate::draw::container) fn ties_after_lines(doc: &mut Document, page: u32, s: &Structure) -> Result<(), Problem> {
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        let Some(laid) = graph.laid.of(&p, s.lanes)? else { return Ok(()) };
        let Some(lines) = &laid.lines else { return Ok(()) };
        let standing = standing_in(&p, &laid.structure)?;
        let all: HashSet<u32> = standing.iter().copied().collect();
        for id in &standing {
            // A connector glued to two shapes takes the phase that both are in, in the step after the edit.
            if flow_ties::both_shapes(&p, &mut graph, *id)?.is_some() {
                continue;
            }
            // An item of a classifier goes where its classifier goes.
            let lies = p.list_of(*id)?.filter(|list| all.contains(list)).unwrap_or(*id);
            if let Some(b) = p.bounds(lies)?
                && !p.on_locked_layer(*id)?
            {
                follow_line(&p, &mut graph, (&laid.structure, lines), *id, lines.phase_of(b))?;
            }
        }
        graph
    };
    graph.write(doc, page)?;
    Ok(())
}

/// Puts the shape `id` of a structure in the phase `at`, which it lies in now, and takes it out of the others. A phase that keeps it by a lock keeps it alone.
fn follow_line(page: &Page<'_>, graph: &mut Graph, (s, lines): (&Structure, &PhaseLines), id: u32, at: Option<u32>) -> Result<(), Problem> {
    let Some(ties) = page.plain_ties(id)? else { return Ok(()) };
    let named = ties.ids(IN_CONTAINER);
    let in_lanes = |holder: &u32| *holder == s.lanes || lines.holds(*holder);
    // A shape that names no part of the structure as its container is not one of its own: one on the edge of a lane, or one that a file names on one side alone.
    let mut own = false;
    for holder in named.iter().filter(|holder| !ties.ids_on_edge(**holder)) {
        own |= in_lanes(holder) || page.candidate(*holder)?.role == Role::Lane;
    }
    if !own {
        return Ok(());
    }
    let mut old = Vec::new();
    for phase in named.iter().copied().filter(|holder| lines.holds(*holder) && Some(*holder) != at) {
        let cand = page.candidate(phase)?;
        if cand.locked || cand.on_locked_layer {
            return Ok(());
        }
        old.push(phase);
    }
    let new = at.filter(|phase| !named.contains(phase));
    for phase in &old {
        graph.leave(page, *phase, id)?;
    }
    let mut joined = false;
    if let Some(phase) = new
        && takes(page, graph, phase, id)?
    {
        graph.join(page, phase, id, None)?;
        joined = true;
        if !named.contains(&s.lanes) && takes(page, graph, s.lanes, id)? {
            graph.join(page, s.lanes, id, None)?;
        }
    }
    if joined { in_order(page, graph, id) } else { Ok(()) }
}

// ---- each shape once --------------------------------------------------------------------------------------------------------------------------------------------

/// The shapes that stand in the structure `s`: each one that a lane, the list of lanes or a phase names as its member, once, those of the lanes first. The parts of the structure are not among them.
pub(in crate::draw::container) fn standing_in(page: &Page<'_>, s: &Structure) -> Result<Vec<u32>, Problem> {
    let lanes = page.list_members_of(s.lanes)?;
    let phases = match s.phases {
        Some(list) => page.list_members_of(list)?,
        None => Vec::new(),
    };
    let parts: HashSet<u32> =
        s.frame.into_iter().chain([s.lanes]).chain(s.phases).chain(lanes.iter().copied()).chain(phases.iter().copied()).collect();
    let mut out = Unique::new();
    for holder in lanes.iter().chain([&s.lanes]).chain(&phases) {
        for id in page.members_of(*holder)? {
            page.work.charge(1)?;
            if !parts.contains(&id) {
                out.push(id);
            }
        }
    }
    Ok(out.into_vec())
}

/// Takes out of `parts`, the shapes that `holder` holds as a whole, those that a lane of its structure holds, when `holder` is a list of lanes or a phase: they are the lane's, and it is through the
/// lane that they are copied, deleted and carried. A shape that no lane holds stays: a locked lane took none.
pub(in crate::draw::container) fn leave_to_lanes(page: &Page<'_>, holder: u32, parts: &mut Vec<u32>) -> Result<(), Problem> {
    match lists::role(page, holder)? {
        Role::Lanes => {
            let lanes: HashSet<u32> = page.list_members_of(holder)?.into_iter().collect();
            let held = page.held_by_lanes(holder)?;
            parts.retain(|part| lanes.contains(part) || !held.contains(part));
        }
        Role::Phase => {
            let Some(s) = structure_of(page, holder)? else { return Ok(()) };
            let held = page.held_by_lanes(s.lanes)?;
            let named: HashSet<u32> = page.members_of(s.lanes)?.into_iter().collect();
            parts.retain(|part| !held.contains(part) && !named.contains(part));
        }
        _ => {}
    }
    Ok(())
}
