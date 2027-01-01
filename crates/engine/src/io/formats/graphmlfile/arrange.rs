//! Where things stand on a page: a file's own layout is kept, and a graph without one is laid out by Re-Layout Page's flowchart style down the page, or, when it has groups,
//! a level at a time ([`super::nest`]). The page is fitted round what is on it.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_graphml::notes::class;
use diacraft_graphml::{Graph, Notes};
use diacraft_layout::Direction;
use diacraft_render::page_paper_size;

use super::plane::{Plane, centre};
use crate::draw::relayout::{DEFAULT_SPACING_INCHES, STRAIGHT_BENDS_AT_LANES};
use crate::graphpage::NoMemory;
use crate::graphpage::arrange::{Arranged, Drawn, Flowing, MARGIN, RankLines, fit, lay_out, part, route, to_margins, within, work_out};
use crate::graphpage::cells::put;
use crate::graphpage::paper::paper_of;
use crate::stencil::plain;

/// How Re-Layout Page lays a graph out that says nothing of it: down the page, with the spaces a page has and right-angle connectors.
pub(super) const FLOWING: Flowing = Flowing {
    direction: Direction::TopToBottom,
    gaps: (DEFAULT_SPACING_INCHES, DEFAULT_SPACING_INCHES),
    lines: RankLines::RightAngle,
    straight_bends: STRAIGHT_BENDS_AT_LANES,
};

/// How the nodes of a page are placed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Layout {
    /// As the file says, whose plane lies on the page so.
    File(Plane),
    /// By Re-Layout Page.
    Made,
    /// Group by group, each round its members.
    Nested,
}

impl Layout {
    /// The layout of `graph`: the file's when it gives every node a place.
    pub(super) fn of(graph: &Graph, notes: &mut Notes) -> Layout {
        let missing = || graph.nodes.iter().filter(|node| node.look.is_none_or(|look| look.geometry.is_none()));
        match missing().next() {
            None if !graph.nodes.is_empty() => return Layout::File(plane(graph)),
            // A file is counted once, with the first node it gives no place.
            Some(node) if missing().count() < graph.nodes.len() && notes.get(class::LAYOUT_PARTIAL).is_none() => {
                notes.add(class::LAYOUT_PARTIAL, &node.id);
            }
            _ => {}
        }
        if graph.nodes.iter().any(|node| node.is_group) { Layout::Nested } else { Layout::Made }
    }

    pub(super) fn plane(&self) -> Option<&Plane> {
        match self {
            Layout::File(plane) => Some(plane),
            Layout::Made | Layout::Nested => None,
        }
    }
}

/// The plane of a graph whose every node has a place: the smallest box that holds the nodes, and the ends and the points of the edges, is the page's.
fn plane(graph: &Graph) -> Plane {
    let boxes: Vec<_> = graph.nodes.iter().filter_map(|node| node.look?.geometry).collect();
    let (mut left, mut bottom) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut hold = |(x, y): (f64, f64)| {
        left = left.min(x);
        bottom = bottom.max(y);
    };
    for geometry in &boxes {
        hold((geometry.x, geometry.y + geometry.height));
    }
    for edge in &graph.edges {
        let Some(path) = edge.look.as_ref().and_then(|look| look.path.as_ref()) else { continue };
        path.points.iter().copied().for_each(&mut hold);
        for (end, offset) in [(edge.source, path.source), (edge.target, path.target)] {
            if let Some(middle) = boxes.get(end.node).map(centre) {
                hold((middle.0 + offset.0, middle.1 + offset.1));
            }
        }
    }
    Plane::new(left, bottom)
}

/// Works out every value of the `pages` that hold something, places what is on them and routes the connectors that have no path, within `room` bytes for the drawing and the work.
pub(super) fn arrange(doc: &mut Document, pages: &[(u32, Layout, Drawn)], room: u64) -> Result<Arranged, NoMemory> {
    let filled: Vec<_> = pages.iter().filter(|(page, ..)| doc.page(*page).is_some_and(|page| !page.shapes.is_empty())).collect();
    if filled.is_empty() {
        return Ok(Arranged::default());
    }
    within(doc, room, |doc| {
        let mut all = Arranged::default();
        for (page, layout, drawn) in filled {
            // A file that gives the places keeps them, and the page ends at what is on it.
            let margin = if matches!(layout, Layout::File(_)) { 0.0 } else { MARGIN };
            to_margins(doc, *page, drawn, margin);
            work_out(doc, *page)?;
            let one = match layout {
                Layout::Made => lay_out(doc, *page, &FLOWING, drawn),
                Layout::File(_) | Layout::Nested => {
                    let left_unrouted = route(doc, *page, &drawn.unrouted);
                    part(doc, *page, &drawn.bundles);
                    let refused = fit(doc, *page, drawn, margin).err();
                    if refused.is_none() && matches!(layout, Layout::File(_)) {
                        set_paper(doc, *page);
                    }
                    Arranged { left_unrouted, refused }
                }
            };
            all.left_unrouted = all.left_unrouted.saturating_add(one.left_unrouted);
            all.refused = all.refused.or(one.refused);
        }
        Some(all)
    })
}

/// Gives the page `page` the paper of the size its cells give and the way it is held.
fn set_paper(doc: &mut Document, page: u32) {
    let Some((width, height)) = page_paper_size(doc, page) else { return };
    let (kind, way) = paper_of(width, height);
    if let Some(page) = crate::draw::page_mut(doc, page) {
        let sheet = Arc::make_mut(&mut page.sheet);
        if let Some(kind) = kind {
            put(sheet, "PaperKind", plain(f64::from(kind)));
        }
        put(sheet, "PrintPageOrientation", plain(way.print_code()));
    }
}
