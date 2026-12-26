//! What a move, a drop or a paste of shapes does to membership, and the fitting that follows: the step every
//! command that puts shapes somewhere ends with.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::super::fit::{Cause, Fitted, refit, without_whole};
use super::super::page::{Page, Unique};
use super::super::{items, lists};
use super::{Graph, arrive as arrive_in};
use crate::draw::Problem;
use crate::draw::container::Zone;
use crate::snap::DEFAULT_ZOOM;

/// Shapes a command put where they are.
struct Arrival<'a> {
    ids: &'a [u32],
    /// The shapes among them that did not go anywhere (a move's locks left them where they were): they join and leave nothing, and are counted among the shapes moved for what the
    /// others are to them as before.
    still: &'a HashSet<u32>,
    /// The zone a classifier list takes a shape by.
    zone: Zone,
    /// For a duplicate, the shape each of `ids` was copied from.
    copies: &'a HashMap<u32, u32>,
    /// The drawing before the command moved them: `None` for shapes that are new on the page.
    before: Option<&'a Document>,
}

/// What a drop of `ids`, shapes that are new on the page, did to membership, and the fitting that followed. A page none of whose shapes may be a container is told by the session's index of its
/// chunks and is not read (`page_index.rs`); any other is read whole. → the containers fitted, and those on a locked layer passed over, which the command notes.
pub(crate) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Fitted, Problem> {
    arrive_but(doc, page, ids, &HashSet::new(), DEFAULT_ZOOM)
}

/// [`arrive`] where the shapes `still` among `ids` did not go anywhere. `zoom` is the screen's points to a paper inch at the gesture, which sets how deep the band below a classifier list is.
pub(crate) fn arrive_but(doc: &mut Document, page: u32, ids: &[u32], still: &HashSet<u32>, zoom: f64) -> Result<Fitted, Problem> {
    arrive_with_zone(doc, page, ids, still, Zone::BoxAndBand { zoom }, &HashMap::new())
}

/// [`arrive_but`] with the zone a classifier list takes a shape by named: a paste gives the box alone. `copies` names, for a duplicate, the shape each of `ids` was copied from:
/// a copy of an item of a classifier list joins that list right after its source, and takes no zone test.
pub(crate) fn arrive_with_zone(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    still: &HashSet<u32>,
    zone: Zone,
    copies: &HashMap<u32, u32>,
) -> Result<Fitted, Problem> {
    take_in(doc, page, &Arrival { ids, still, zone, copies, before: None })
}

/// [`arrive_but`] after a move of `ids` in the drawing that was `before`. A shape that was moved out of a locked container stays its member, and a container that went whole, with all it holds by
/// one vector, is not fitted.
pub(crate) fn arrive_moved(
    doc: &mut Document,
    before: &Document,
    page: u32,
    ids: &[u32],
    still: &HashSet<u32>,
    zoom: f64,
) -> Result<Fitted, Problem> {
    take_in(doc, page, &Arrival { ids, still, zone: Zone::BoxAndBand { zoom }, copies: &HashMap::new(), before: Some(before) })
}

/// Joins the shapes of `arrival` to what they stand in and takes them out of what they left, and fits the containers whose members changed.
fn take_in(doc: &mut Document, page: u32, arrival: &Arrival<'_>) -> Result<Fitted, Problem> {
    let Arrival { ids, still, zone, copies, before } = *arrival;
    if ids.is_empty() || !crate::draw::page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(Fitted::default());
    }
    // An event attached to an activity went where the activity went.
    let ids: &[u32] = &crate::draw::attached::with_events(doc, page, ids)?;
    let (graph, affected, passed, arrived) = {
        let p = Page::read(doc, page)?;
        if p.containers.is_empty() {
            return Ok(Fitted::default());
        }
        let mut graph = Graph::new();
        let (affected, arrived) = arrive_all(&p, &mut graph, ids, still, zone, copies)?;
        (graph, affected, p.passed_over(), arrived)
    };
    // New shapes stand where they were put, tied to nothing round them so far.
    let put = doc.clone();
    let before = before.unwrap_or(&put);
    graph.write(doc, page)?;
    // Before the layouts: a new row is turned as its list is, and one that went into another classifier takes that one's inside width.
    items::settle_arrivals(doc, page, &arrived)?;
    for list in arrived.lists {
        items::lay_out_classifier(doc, page, list)?;
    }
    let affected = without_whole(doc, before, page, ids, affected)?;
    let fitted = if affected.is_empty() { Fitted::default() } else { refit(doc, page, &affected, Cause::Edit(before))? }.passed(passed);
    // A lane or a phase that was moved is put in its place in its list by where it lies, and the list is laid out again.
    lists::after_move(doc, page, ids)?;
    Ok(fitted)
}

/// Membership after a drop, a move or a paste of `ids`: first the classifier lists (a shape that joins one is its item and not a member of the container round it for its own
/// place), then the containers, then the items take the containers their classifier is in. → the containers whose members changed, and what the move did to the
/// classifiers.
fn arrive_all(
    p: &Page<'_>,
    graph: &mut Graph,
    ids: &[u32],
    still: &HashSet<u32>,
    zone: Zone,
    copies: &HashMap<u32, u32>,
) -> Result<(Vec<u32>, items::Arrived), Problem> {
    let classifiers = items::Classifiers::read(p)?;
    let arrived = items::arrive(p, &classifiers, graph, ids, still, zone, copies)?;
    let rest: Vec<u32> = ids.iter().copied().filter(|id| !arrived.items.contains(id)).collect();
    let mut affected = Unique::new();
    for c in arrive_in(p, graph, &rest, still)? {
        affected.push(c);
    }
    let mut follow: Vec<(u32, Vec<u32>)> = arrived.joined.clone();
    for id in ids {
        if let Some(items) = classifiers.items_of(*id) {
            follow.push((*id, items.to_vec()));
        }
    }
    for c in items::follow_containers(p, &classifiers, graph, &follow)? {
        affected.push(c);
    }
    // A classifier whose items changed is a different size: the containers it is in are fitted to it.
    for list in &arrived.lists {
        for c in graph.containers_of(p, *list)? {
            affected.push(c);
        }
    }
    Ok((affected.into_vec(), arrived))
}
