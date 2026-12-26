//! The containers of a connector (`docs/commands/containers.md` "A connector's containers"): one glued to two shapes is a member of every container that holds both,
//! at any depth, and of no other. That is their lane, the list of lanes, the phase, an expanded sub-process and any other container; the frame of a flowchart or a pool holds none.
//!
//! * [`follow_flows`] is the one step that decides, at the end of an edit and in its undo step, whatever the edit was: it asks for the connectors the edit touched ([`Touched`]) and for no other.
//! * [`settle`] gives one connector its containers, from the two shapes it is glued to ([`both_shapes`]).
//! * A connector with a loose end goes by where it lies, as any shape does ([`super::arrive`]). An end glued to a line, a connector or a guide counts as loose.
//! * [`tie_flows`] gives the connectors of a page made of a file theirs, for an open is no edit.
//!
//! Each tie is worked out by itself. A container that a lock holds (Lock Container, a locked layer) takes no connector and loses none.

mod above;
mod glue;
mod touched;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, ShapeType, SheetRef};

use self::above::Above;
pub(super) use self::glue::Glue;
use self::touched::Touched;
use super::{Graph, arrive, lane_ties};
use crate::draw::container::lists::Role;
use crate::draw::container::lock_holds;
use crate::draw::container::page::Page;
use crate::draw::{Problem, connector_split, page_index};

/// The step of an edit that gives the connectors it touched their containers, in the edit's one undo step: those it made, glued or let go, those it moved with a shape they are
/// glued to, and those glued to a shape whose own containers it changed. A page the edit did not touch, one it made and one with no container are passed by, so that a drawing of a file keeps
/// the ties it was read with until an edit touches a connector or one of its shapes.
pub(crate) fn follow_flows(before: &Document, doc: &mut Document) -> Result<(), Problem> {
    for (page, touched) in touched_pages(before, doc) {
        let graph = settled(&Page::read(doc, page)?, touched)?;
        graph.write(doc, page)?;
    }
    Ok(())
}

/// Gives each connector of page `page` that is glued to two shapes its containers: what a file that is opened as a new drawing asks for once its shapes have theirs, for no edit
/// touched them. A connector that ends on another one, as a line from a note to a flow does, joins the containers that hold both its shape and that connector. No other connector is asked for, and nothing
/// moves. The page is read once and written once.
pub(crate) fn tie_flows(doc: &mut Document, page: u32) -> Result<(), Problem> {
    let graph = all_settled(&Page::read(doc, page)?)?;
    graph.write(doc, page)?;
    Ok(())
}

/// The pages that the edit which made `doc` of `before` gives a reason to look at, each with what it touched there.
fn touched_pages(before: &Document, doc: &Document) -> Vec<(u32, Touched)> {
    let mut found = Vec::new();
    for page in doc.pages.iter() {
        let Some(was) = before.pages.iter().find(|p| p.id == page.id) else { continue };
        if Arc::ptr_eq(page, was) || !page_index::ask(|index| index.may_hold_containers(doc, page.id)) {
            continue;
        }
        let touched = Touched::read(before, doc, page.id);
        if !touched.is_empty() {
            found.push((page.id, touched));
        }
    }
    found
}

/// The shapes of page `page` with both ends glued. Their ends go with what they are glued to, so that a move of a container writes no cell of them.
pub(crate) fn glued_at_both_ends(doc: &Document, page: u32) -> HashSet<u32> {
    doc.page(page).map_or_else(HashSet::new, |on| Glue::read(on.connects.iter()).with_both_ends())
}

/// The two shapes of the page that the one-dimensional shape `id` is glued to, the one at its begin first. A shape in a group counts as the outermost group that holds it. `None` for any other
/// shape and for one with an end that is loose, or glued to a line, a connector or a guide.
pub(in crate::draw::container) fn both_shapes(page: &Page<'_>, graph: &mut Graph, id: u32) -> Result<Option<[u32; 2]>, Problem> {
    let Some([begin, end]) = both_ends(page, graph, id)? else { return Ok(None) };
    Ok(shape_at_end(page, begin).zip(shape_at_end(page, end)).map(|(begin, end)| [begin, end]))
}

/// What the two ends of the one-dimensional shape `id` are glued to, whatever it is. `None` for any other shape and for one with a loose end.
fn both_ends(page: &Page<'_>, graph: &mut Graph, id: u32) -> Result<Option<[u32; 2]>, Problem> {
    if !page.sheet(id).is_some_and(|sheet| page.reader.is_one_d(&sheet)) {
        return Ok(None);
    }
    let [begin, end] = graph.glue(page)?.of(id);
    Ok(begin.zip(end).map(|(begin, end)| [begin, end]))
}

/// Gives the connector `id`, which is glued to the shapes `ends`, its containers: it joins each that holds both and leaves the others. A connector on a locked layer keeps its ties, and so does one whose
/// ties are no list. → the containers it joined, the innermost first.
fn settle(page: &Page<'_>, graph: &mut Graph, above: &mut Above, id: u32, ends: [u32; 2]) -> Result<Vec<u32>, Problem> {
    if page.on_locked_layer(id)? || !page.usable(id)? {
        return Ok(Vec::new());
    }
    let both = above.of_both(page, graph, ends)?;
    let now = graph.containers_of(page, id)?;
    let (wanted, held): (HashSet<u32>, HashSet<u32>) = (both.iter().copied().collect(), now.iter().copied().collect());
    let mut changed = false;
    for holder in now.iter().filter(|holder| !wanted.contains(holder)) {
        let cand = page.candidate(*holder)?;
        if cand.usable && !cand.on_locked_layer && !lock_holds(page, *holder, id)? {
            graph.leave(page, *holder, id)?;
            changed = true;
        }
    }
    let mut joined = Vec::new();
    for holder in both.into_iter().filter(|holder| !held.contains(holder)) {
        if takes(page, graph, holder, id)? {
            graph.join(page, holder, id, None)?;
            joined.push(holder);
        }
    }
    if changed || !joined.is_empty() {
        lane_ties::in_order(page, graph, id)?;
    }
    Ok(joined)
}

/// Gives those of the shapes `ids`, which a command names to be put in a container, that are glued to two shapes the containers they have by these: no command puts one in another. `joined` is told of each that joined a
/// container, with the innermost. → the other shapes, in their order.
pub(in crate::draw::container) fn settle_named(
    page: &Page<'_>,
    graph: &mut Graph,
    ids: &[u32],
    mut joined: impl FnMut(u32, u32),
) -> Result<Vec<u32>, Problem> {
    let mut above = Above::default();
    let mut rest = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(ends) = both_shapes(page, graph, *id)? else {
            rest.push(*id);
            continue;
        };
        if let Some(holder) = settle(page, graph, &mut above, *id, ends)?.first() {
            joined(*id, *holder);
        }
    }
    Ok(rest)
}

/// The ties of the page once each connector of `touched` has its containers, in drawing order.
fn settled(page: &Page<'_>, touched: Touched) -> Result<Graph, Problem> {
    let mut graph = Graph::new();
    if page.containers.is_empty() {
        return Ok(graph);
    }
    let mut lines = touched.lines;
    lines.extend(glued_to(page, &mut graph, touched.moved)?);
    let mut placed: Vec<(usize, u32)> = lines.into_iter().filter_map(|id| page.at(id).map(|at| (at, id))).collect();
    placed.sort_unstable();
    let mut above = Above::default();
    let mut loose = Vec::new();
    for (_, id) in placed {
        page.work.charge(1)?;
        crate::tally::draw::flow_asked();
        if let Some(ends) = both_shapes(page, &mut graph, id)? {
            settle(page, &mut graph, &mut above, id, ends)?;
        } else if touched.free.contains(&id) && goes_by_place(page, &mut graph, id)? {
            loose.push(id);
        }
    }
    // Nothing is sized for them: a container asks for no room for its connectors.
    arrive(page, &mut graph, &loose, &HashSet::new())?;
    Ok(graph)
}

/// The ties of the page once every connector of it that is glued at both ends has its containers, in drawing order.
fn all_settled(page: &Page<'_>) -> Result<Graph, Problem> {
    let mut graph = Graph::new();
    if page.containers.is_empty() {
        return Ok(graph);
    }
    let mut placed: Vec<(usize, u32)> = graph.glue(page)?.with_both_ends().into_iter().filter_map(|id| page.at(id).map(|at| (at, id))).collect();
    placed.sort_unstable();
    let mut above = Above::default();
    let mut on_lines = Vec::new();
    for (_, id) in placed {
        page.work.charge(1)?;
        let Some(ends) = both_ends(page, &mut graph, id)? else { continue };
        if let [Some(begin), Some(end)] = ends.map(|to| shape_at_end(page, to)) {
            settle(page, &mut graph, &mut above, id, [begin, end])?;
        } else {
            on_lines.push((id, ends));
        }
    }
    // What another connector is in is known only now.
    for (id, ends) in on_lines {
        page.work.charge(1)?;
        settle(page, &mut graph, &mut above, id, ends)?;
    }
    Ok(graph)
}

/// The lines glued to one of the shapes `moved`, or to a shape that one of them holds, at any depth.
fn glued_to(page: &Page<'_>, graph: &mut Graph, moved: HashSet<u32>) -> Result<BTreeSet<u32>, Problem> {
    if moved.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut stack: Vec<u32> = moved.iter().copied().filter(|id| page.is_container(*id)).collect();
    let mut reached = moved;
    while let Some(next) = stack.pop() {
        for member in graph.near(page, next, true)? {
            page.work.charge(1)?;
            if reached.insert(member) && page.is_container(member) {
                stack.push(member);
            }
        }
    }
    let on_one = |to: u32| if page.has(to) { reached.contains(&to) } else { outermost(page, to).is_some_and(|top| reached.contains(&top)) };
    Ok(graph.glue(page)?.lines_on(on_one))
}

/// Whether the shape `id`, which the edit made or whose glue it changed, is a connector that no shape holds by an end, and so goes by where it lies. An item of a list has the containers of its list.
fn goes_by_place(page: &Page<'_>, graph: &mut Graph, id: u32) -> Result<bool, Problem> {
    let Some(sheet) = page.sheet(id) else { return Ok(false) };
    if !page.reader.is_one_d(&sheet) || !connector_split::is_connector(&page.reader, &sheet) {
        return Ok(false);
    }
    if graph.glue(page)?.of(id).into_iter().flatten().any(|to| shape_at_end(page, to).is_some()) {
        return Ok(false);
    }
    Ok(page.list_of(id)?.is_none() && !page.on_locked_layer(id)?)
}

/// The shape of the page's own list that an end glued to the shape `to` is on: `to`, or the outermost group round it. `None` for a line, a connector and a guide, and for a shape the page does not hold.
fn shape_at_end(page: &Page<'_>, to: u32) -> Option<u32> {
    let top = if page.has(to) { to } else { outermost(page, to)? };
    let at = page.shape_ref(top)?;
    let is_guide = page.doc.shape(&at)?.kind == ShapeType::Guide;
    (!is_guide && !page.reader.is_one_d(&SheetRef::Shape(at))).then_some(top)
}

/// The outermost group that holds the shape `id` of a group.
fn outermost(page: &Page<'_>, id: u32) -> Option<u32> {
    let at = page_index::find_shape(page.doc, page.id, id)?;
    let first = usize::try_from(*at.path.first()?).ok()?;
    page.doc.page(page.id)?.shapes.get(first).map(|shape| shape.id)
}

/// Whether the container `holder`, which holds both shapes of the connector `id`, takes it: one that takes members and admits it, a list of lanes or a phase, and none that a lock holds.
fn takes(page: &Page<'_>, graph: &mut Graph, holder: u32, id: u32) -> Result<bool, Problem> {
    let cand = page.candidate(holder)?;
    let fits = matches!(cand.role, Role::Lanes | Role::Phase) || (cand.takes && page.admits(holder, id)?);
    Ok(fits && lane_ties::takes(page, graph, holder, id)?)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/container/membership/flow_ties/tests.rs"]
mod tests;
