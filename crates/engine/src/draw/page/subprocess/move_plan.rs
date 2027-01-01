//! What Create from Selection moves and what it leaves, worked out before anything changes.
//!
//! What a cut of the selected shapes takes goes, with the events attached to it. Which connectors go is told by their ends ([`moving_lines`]): a connector stays when an end of it is
//! free or on a shape that stays, and its end on a shape that goes is then glued to the shape left in their place.

mod ends;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef};

use self::ends::{LineRead, On, is_line, read_lines};
use super::attached::glued_events;
use super::takes::Taken;
use crate::draw::clipboard::taken_by_copy;
use crate::draw::container::{Holders, with_contents};
use crate::draw::scan::Named;
use crate::draw::ties::{TARGET, Ties};
use crate::draw::{EndGlue, Problem, Reader, Which, connector_info, data_graphic};

/// Where an end of a connector is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EndAt {
    /// Glued to nothing.
    Free,
    /// On a shape that is no connector and goes.
    Going,
    /// On a shape that is no connector and stays.
    Staying,
    /// On the connector at this place of the list.
    Line(usize),
}

/// A connector as the rule of the ends sees it.
#[derive(Clone, Copy, Debug)]
struct Line {
    ends: [EndAt; 2],
    /// It was selected, or a container that goes holds it: it goes too when it is glued to nothing.
    along: bool,
}

/// An end that is on something that goes, of a connector that stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Crossing {
    pub line: u32,
    pub which: Which,
    /// The shape of the page itself that the end is on.
    pub on: u32,
    /// Whether the connector counts for the place of the shape left: it joins a shape that goes and one that stays, neither of them a connector.
    pub counts: bool,
}

/// A selected connector that stays and of which a copy goes along, with the glue of its ends that are on what goes.
#[derive(Clone, Debug)]
pub(super) struct LineCopy {
    pub id: u32,
    pub ends: Vec<(Which, EndGlue)>,
}

/// What Create from Selection does with the shapes of a page.
pub(super) struct MovePlan {
    /// What the move is given: the selected shapes in the order they were selected, the events attached to what goes, and the connectors that go.
    pub(super) named: Vec<u32>,
    /// The shapes of the page itself that go and are no connectors, in drawing order.
    pub(super) shapes: Vec<(u32, ShapeRef)>,
    /// The `ID`s of `shapes`.
    pub(super) going: HashSet<u32>,
    /// The selected shapes that make the block: no connector, and no callout or data graphic that goes with a shape.
    pub(super) block: Vec<ShapeRef>,
    /// The ends to glue to the shape left, in drawing order.
    pub(super) crossings: Vec<Crossing>,
    /// The selected connectors that stay, in drawing order.
    pub(super) stayed: Vec<u32>,
    pub(super) copies: Vec<LineCopy>,
    /// Each connector that stays and that a container which goes holds, after that container.
    pub(super) ties: Vec<(u32, u32)>,
    /// The events of the page whose handle is glued to an activity, each with the activity.
    pub(super) events: HashMap<u32, u32>,
}

/// What the ends of the connectors say of them.
#[derive(Default)]
struct Sorted {
    lines: Vec<u32>,
    stayed: Vec<u32>,
    copies: Vec<LineCopy>,
    crossings: Vec<Crossing>,
}

/// What Create from Selection does with the shapes `taken` of page `page`.
pub(super) fn plan_move(doc: &Document, page: u32, taken: &Taken) -> Result<MovePlan, Problem> {
    let events = glued_events(doc, page)?;
    let mut named = with_events(doc, page, taken, &events)?;
    let reader = Reader::new(doc);
    let (held, shapes): (Vec<_>, Vec<_>) = taken_by_copy(doc, page, &named)?.into_iter().partition(|(_, at)| is_line(&reader, at));
    let going: HashSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let held: HashSet<u32> = held.into_iter().map(|(id, _)| id).collect();
    let chosen: HashSet<u32> = taken.lines.iter().copied().collect();
    let along: HashSet<u32> = chosen.union(&held).copied().collect();
    let lines = read_lines(doc, page, &reader, &along)?;
    let sorted = sort_lines(doc, page, &lines, &going, &along, &chosen);
    named.extend(sorted.lines.iter().copied().filter(|id| !held.contains(id)));
    let gone: HashSet<u32> = sorted.lines.iter().copied().collect();
    let ties = held_by(doc, page, &shapes, &held.difference(&gone).copied().collect())?;
    let block = block_of(doc, page, taken, &going)?;
    let Sorted { stayed, copies, crossings, .. } = sorted;
    Ok(MovePlan { named, shapes, going, block, crossings, stayed, copies, ties, events })
}

/// The selected shapes that are no connectors, and the events attached to an activity among what they hold.
fn with_events(doc: &Document, page: u32, taken: &Taken, events: &HashMap<u32, u32>) -> Result<Vec<u32>, Problem> {
    let mut named: Vec<u32> = taken.shapes.iter().map(|shape| shape.id).collect();
    if events.is_empty() {
        return Ok(named);
    }
    let held: HashSet<u32> = with_contents(doc, page, &named)?.into_iter().collect();
    let mut more: Vec<u32> = events
        .iter()
        .map(|(event, activity)| (*event, *activity))
        .filter(|(event, activity)| held.contains(activity) && !held.contains(event))
        .map(|(event, _)| event)
        .collect();
    more.sort_unstable();
    named.extend(more);
    Ok(named)
}

/// Whether each of `lines` goes: it does when both its ends are on what goes, or when it is glued to nothing and goes along. An end on another connector counts by where that one
/// goes. One not settled when nothing more follows, as in a ring, stays.
///
/// A connector is looked at once, and again only when one that it is glued to was settled: at most three looks for each.
fn moving_lines(lines: &[Line]) -> Vec<bool> {
    let mut glued_to: Vec<Vec<usize>> = vec![Vec::new(); lines.len()];
    for (at, line) in lines.iter().enumerate() {
        for end in line.ends {
            if let EndAt::Line(to) = end
                && let Some(list) = glued_to.get_mut(to)
            {
                list.push(at);
            }
        }
    }
    let mut settled: Vec<Option<bool>> = vec![None; lines.len()];
    let mut work: Vec<usize> = (0..lines.len()).rev().collect();
    while let Some(at) = work.pop() {
        if settled.get(at).copied().flatten().is_some() {
            continue;
        }
        crate::tally::draw::moving_line_looked_at();
        let Some(goes) = lines.get(at).and_then(|line| verdict(line, &settled)) else { continue };
        if let Some(place) = settled.get_mut(at) {
            *place = Some(goes);
        }
        work.extend(glued_to.get_mut(at).map(std::mem::take).unwrap_or_default());
    }
    settled.into_iter().map(|goes| goes == Some(true)).collect()
}

/// Whether the connector goes, by what is `settled` of the others: `None` while that does not say.
fn verdict(line: &Line, settled: &[Option<bool>]) -> Option<bool> {
    if line.ends == [EndAt::Free, EndAt::Free] {
        return Some(line.along);
    }
    let [begin, end] = line.ends.map(|end| match end {
        EndAt::Free | EndAt::Staying => Some(false),
        EndAt::Going => Some(true),
        EndAt::Line(at) => settled.get(at).copied().flatten(),
    });
    match (begin, end) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

/// Sorts the connectors `lines` of the page into those that go and those that stay. `going` are the shapes that go, `along` the connectors that go when they are glued to nothing, and
/// `chosen` the selected ones.
fn sort_lines(doc: &Document, page: u32, lines: &[LineRead], going: &HashSet<u32>, along: &HashSet<u32>, chosen: &HashSet<u32>) -> Sorted {
    let at = |on: On| match on {
        On::Nothing => EndAt::Free,
        On::Shape(id) if going.contains(&id) => EndAt::Going,
        On::Shape(_) => EndAt::Staying,
        On::Line(place) => EndAt::Line(place),
    };
    // One inside a group goes and stays with its group: nothing is glued to it by itself, so what the rule says of it is not asked.
    let moves = moving_lines(&lines.iter().map(|line| Line { ends: line.ends.map(at), along: along.contains(&line.id) }).collect::<Vec<_>>());
    let goes = |place: usize| moves.get(place).copied().unwrap_or(false);
    let mut sorted = Sorted::default();
    for (place, line) in lines.iter().enumerate() {
        let gone = line.inside.map_or_else(|| goes(place), |group| going.contains(&group));
        if gone {
            sorted.lines.extend(line.inside.is_none().then_some(line.id));
            continue;
        }
        let stays = |on: On| matches!(on, On::Shape(id) if !going.contains(&id));
        let [begin, end] = line.ends;
        let mut ends = Vec::new();
        for (which, on, other) in [(Which::Begin, begin, end), (Which::End, end, begin)] {
            let (on, counts) = match on {
                On::Shape(id) if going.contains(&id) => (id, stays(other)),
                On::Line(to) if goes(to) => (lines.get(to).map_or(0, |to| to.id), false),
                _ => continue,
            };
            sorted.crossings.push(Crossing { line: line.id, which, on, counts });
            ends.push(which);
        }
        if line.inside.is_none() && chosen.contains(&line.id) {
            sorted.stayed.push(line.id);
            if !ends.is_empty() {
                let info = connector_info(doc, page, line.id);
                let glue = |which: Which| if which == Which::Begin { info.begin } else { info.end };
                sorted.copies.push(LineCopy { id: line.id, ends: ends.into_iter().filter_map(|which| Some((which, glue(which)?))).collect() });
            }
        }
    }
    sorted
}

/// The connectors `staying` that a container among `shapes`, which go, names: each after that container. A connector in a lane is named by the list of lanes and by a phase too.
fn held_by(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)], staying: &HashSet<u32>) -> Result<Vec<(u32, u32)>, Problem> {
    let mut ties = Vec::new();
    if staying.is_empty() {
        return Ok(ties);
    }
    let holders = Holders::read(doc, page)?;
    for (container, _) in shapes.iter().filter(|(id, _)| holders.is_container(*id)) {
        let named = holders.members_of(*container)?.into_iter().chain(holders.list_members_of(*container)?);
        ties.extend(named.filter(|part| staying.contains(part)).map(|part| (*container, part)));
    }
    Ok(ties)
}

/// The places of the selected shapes that make the block: all but the callouts and the data graphics that go with a shape among `going`. All of them when nothing else is left.
fn block_of(doc: &Document, page: u32, taken: &Taken, going: &HashSet<u32>) -> Result<Vec<ShapeRef>, Problem> {
    let mut led: HashMap<u32, Vec<u32>> = HashMap::new();
    for shape in &taken.shapes {
        let Some(held) = doc.shape(&shape.at) else { continue };
        let callout_of = Ties::of_shape(held).map(|ties| ties.targets(TARGET)).unwrap_or_default();
        let shown = if data_graphic::is_graphic(held) { data_graphic::host_of(held) } else { None };
        let leads: Vec<u32> = callout_of.into_iter().chain(shown).filter(|lead| *lead != shape.id).collect();
        if !leads.is_empty() {
            led.insert(shape.id, leads);
        }
    }
    let every = || -> Vec<ShapeRef> { taken.shapes.iter().map(|shape| shape.at.clone()).collect() };
    if led.is_empty() {
        return Ok(every());
    }
    let named = Named::of(doc, page, led.values().flatten().copied())?;
    let top = |id: u32| {
        let at = named.get(id)?;
        doc.shape(&ShapeRef { owner: at.owner, path: at.path.get(..1)?.to_vec() }).map(|shape| shape.id)
    };
    let follows =
        |id: u32| led.get(&id).is_some_and(|leads| leads.iter().any(|lead| top(*lead).is_some_and(|top| top != id && going.contains(&top))));
    let block: Vec<ShapeRef> = taken.shapes.iter().filter(|shape| !follows(shape.id)).map(|shape| shape.at.clone()).collect();
    Ok(if block.is_empty() { every() } else { block })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/subprocess/move_plan/tests.rs"]
mod tests;
