//! What is on each page, from the back to the front.

use std::collections::HashSet;

use super::board::Board;
use super::spot::Spot;
use crate::limits::MAX_COORDINATE;
use crate::raw::{Origin, Owner, RawBounds, RawDiagram, RawShape, Ref, Source};
use crate::write::model::Look;

/// The pages, each with its pools and their lanes, the groups, the shapes drawn open, the other steps, the artifacts and the data, the boundary events and the connectors. A page that nothing
/// is on is not one, unless there is no other.
pub(super) fn list<'a>(board: &mut Board<'_, 'a>) -> Vec<RawDiagram<'a>> {
    let mut pages: Vec<RawDiagram<'a>> = Vec::new();
    for (name, is_placed) in std::mem::take(&mut board.pages).into_iter().zip(&board.is_placed) {
        let source = if *is_placed { Source::Worked(board.units) } else { Source::Open };
        pages.push(RawDiagram { name, source, ..RawDiagram::default() });
    }
    let mut add = |page: Option<usize>, shape: RawShape<'a>| {
        if let Some(page) = page.and_then(|page| pages.get_mut(page)) {
            page.shapes.push(shape);
        }
    };
    for (at, spot) in board.pools.iter().enumerate().filter(|(at, _)| board.is_framed(*at)) {
        let id = board.raw.participants.get(at).map(|pool| pool.id);
        let is_vertical = board.is_vertical(at);
        add(spot.page, RawShape { is_vertical, ..shape(id, Owner::Participant(at), spot) });
        for lane in board.lanes_of(at) {
            let Some((spot, given)) = board.lanes.get(lane).zip(board.given.lanes.get(lane)) else { continue };
            let Some(drawn) = given.drawn else { continue };
            add(spot.page, RawShape { is_vertical, ..shape(Some(given.id), Owner::Lane(drawn), spot) });
        }
    }
    let expanded: HashSet<usize> = board.expanded.iter().copied().collect();
    for node in in_order(board, &expanded) {
        let Some((spot, raw)) = board.nodes.get(node).zip(board.raw.nodes.get(node)) else { continue };
        add(spot.page, RawShape { is_expanded: expanded.contains(&node), ..shape(Some(raw.id), Owner::Node(node), spot) });
    }
    for (page, edge) in std::mem::take(&mut board.edges) {
        if let Some(page) = pages.get_mut(page) {
            page.edges.push(edge);
        }
    }
    if pages.len() > 1 {
        pages.retain(|page| !page.shapes.is_empty());
    }
    pages
}

/// The shapes that are drawn, those behind first, each sort of them in the order of the file. A group without a place is not drawn.
fn in_order(board: &Board<'_, '_>, expanded: &HashSet<usize>) -> Vec<usize> {
    let (mut groups, mut steps, mut others, mut events) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for node in (0..board.nodes.len()).filter(|node| board.is_drawn(*node) && !expanded.contains(node)) {
        match board.raw.origin(node) {
            Some(Origin::Group) if board.nodes.get(node).is_none_or(|spot| spot.corner.is_none()) => {}
            Some(Origin::Group) => groups.push(node),
            Some(Origin::Step) => steps.push(node),
            Some(Origin::Boundary) => events.push(node),
            _ => others.push(node),
        }
    }
    let open = board.expanded.iter().copied().filter(|node| board.is_drawn(*node));
    groups.into_iter().chain(open).chain(steps).chain(others).chain(events).collect()
}

/// A shape for the element `owner`, whose id is `id`, where `spot` is.
fn shape<'a>(id: Option<&'a str>, owner: Owner, spot: &Spot<'_>) -> RawShape<'a> {
    RawShape {
        id: "",
        of: Some(Ref { id, found: Some(owner), attribute: "" }),
        bounds: bounds(spot),
        label: None,
        text_size: None,
        is_expanded: false,
        has_marker: false,
        is_vertical: false,
        look: Look::default(),
        settings: Vec::new(),
    }
}

/// The box of `spot`. What the rules have moved past the furthest coordinate stays at it.
fn bounds(spot: &Spot<'_>) -> RawBounds {
    let Some(bounds) = spot.bounds() else { return RawBounds::default() };
    let [x, y] = [bounds.x, bounds.y].map(|at| Some(at.clamp(-MAX_COORDINATE, MAX_COORDINATE)));
    let [width, height] = [bounds.width, bounds.height].map(|length| Some(length.min(MAX_COORDINATE)));
    RawBounds { x, y, width, height }
}
