//! The connectors of a graph's edges, after the shapes and in the order the edges are made.

use std::sync::Arc;

use diacraft_doc::{Connect, Shape};
use diacraft_dot::look::{EdgeLook, EndLook, Glue, GraphLook, Routes};
use diacraft_dot::{Graph, Notes};

use super::arrange::ranks;
use super::look::{letters, line, paragraphs};
use super::loop_ends;
use super::nodes::Nodes;
use super::path::{self, PagePath};
use crate::draw::{Beside, EndGlue, ImportedEnd, TextExtent, imported_connector};
use crate::graphpage::arrange::{Named, RankLines};
use crate::graphpage::cells::{self, PER_INCH, put};
use crate::graphpage::lettering::{self, Families, letters_height};
use crate::graphpage::node::{self, Bundles};
use crate::graphpage::path::{Frame, place_text};
use crate::graphpage::{LABEL_SPACE, Meter, NoMemory};
use crate::stencil::plain;

/// What the model holds for an edge beside its text and its path, and for each point of a path.
const EDGE_BYTES: usize = 40_960;
const POINT_BYTES: usize = 2_048;

/// The setting of a path made by hand, which a route made anew does not replace.
const BY_HAND: f64 = 3.0;

#[derive(Default)]
pub(super) struct Edges {
    pub(super) shapes: Vec<Shape>,
    pub(super) glue: Vec<Connect>,
    /// The connectors the file gives no path.
    pub(super) unrouted: Vec<u32>,
    pub(super) families: Families,
    pub(super) texts: Vec<TextExtent>,
    /// The connectors the file gives no path and the drawing shows, by the two ends they are between.
    pub(super) bundles: Bundles,
    /// The labels of the edges from one node to another that the file gives no path.
    pub(super) names: Vec<Named>,
}

type P = (f64, f64);

/// The connectors of a graph that draws its edges by `routes`.
pub(super) fn lines(routes: Routes) -> RankLines {
    match routes {
        Routes::Curved => RankLines::Curved,
        Routes::RightAngle => RankLines::RightAngle,
        Routes::Straight | Routes::Polyline | Routes::Hidden => RankLines::Straight,
    }
}

pub(super) fn make(graph: &Graph, look: &GraphLook, nodes: &mut Nodes, meter: &mut Meter, notes: &mut Notes) -> Result<Edges, NoMemory> {
    let mut made = Edges::default();
    let first = u32::try_from(graph.nodes.len()).unwrap_or(u32::MAX).saturating_add(1);
    for (id, edge) in (first..).zip(&graph.edges) {
        let edge_look = EdgeLook::read(graph, edge, &nodes.ports, look.layout.is_some(), notes);
        let points = edge_look.path.as_ref().map_or(0, |path| path.points.len());
        meter.charge(EDGE_BYTES.saturating_add(points.saturating_mul(POINT_BYTES)))?;
        // The path on the page, when the file gives one.
        let mut along = edge_look.path.as_ref().zip(look.layout.as_ref()).map(|(path, layout)| path::on_page(path, |at| layout.on_page(at)));
        let Some(mut ends) = ends(nodes, (edge.tail, edge.head), &edge_look, along.as_ref(), meter)? else { continue };
        // A loop whose path ends where it begins has its head's end moved a hair, so that it has its arrowhead.
        if let Some(path) = along.as_mut()
            && let Some(at) = path.keep_apart(ends.0.at, ends.1.at)
        {
            ends.1 = moved_to(ends.1, at, edge.head, nodes, meter)?;
        }
        let (mut connector, glue) = imported_connector(id, ends.0, ends.1);
        let reach = dress(&mut connector, &edge_look, look, along.is_some());
        let frame = Frame::between(ends.0.at, ends.1.at);
        let (label, letters) = (paragraphs(&edge_look.label), letters(&edge_look.letters));
        lettering::write(&mut connector, &label, Some(&letters), &mut made.families, meter)?;
        let mut size = (0.0, 0.0);
        if connector.text.is_some() {
            if let (Some(path), Some(layout)) = (along.as_ref(), look.layout.as_ref()) {
                // Where the file puts it, or half way along the path on a ground that covers the line.
                let at = edge_look.label_at.map(|at| layout.on_page(at));
                place_text(&mut connector, &frame, at.unwrap_or_else(|| path.middle()), at.is_none());
            }
            lettering::set_edge_block(&mut connector);
            size = nodes.ruler.size(&label, &letters);
            // The page holds the margins of the text block too: the space a node leaves round its label.
            let block = (size.0 + 2.0 * LABEL_SPACE.0, size.1 + 2.0 * LABEL_SPACE.1);
            made.texts.push(TextExtent { place: nodes.shapes.len().saturating_add(made.shapes.len()), size: block });
        }
        path::draw(&mut connector, &frame, along);
        if points == 0 {
            made.unrouted.push(id);
            if connector.text.is_some() && !edge_look.hidden && edge.tail != edge.head {
                made.names.push(Named { id, size: (size.0, letters_height(size.1, letters.size)), reach });
            }
            if look.routes != Routes::Hidden && !edge_look.hidden {
                made.bundles.entry(node::between([ends.0, ends.1])).or_default().push(Beside { id, label: size });
            }
        }
        made.glue.extend(glue);
        made.shapes.push(connector);
    }
    Ok(made)
}

/// The look of a connector: its line, its marks and how it is routed. → how far in from its end the longer of its marks reaches, in inches.
fn dress(connector: &mut Shape, look: &EdgeLook, graph: &GraphLook, has_path: bool) -> f64 {
    let sheet = Arc::make_mut(&mut connector.sheet);
    let shown = graph.routes != Routes::Hidden;
    cells::line(sheet, &line(&look.line, shown));
    // The length of the marks, as the size class nearest to it.
    let size = diacraft_mxfile::nearest_end_size(diacraft_dot::wanted_base(look.arrow_size, look.line.weight));
    let mut reach = 0.0_f64;
    for (end, arrow, arrow_size) in [(look.tail, "BeginArrow", "BeginArrowSize"), (look.head, "EndArrow", "EndArrowSize")] {
        let mark = if shown { end.mark } else { 0 };
        reach = reach.max(diacraft_render::line_end_reach(i64::from(mark), i64::from(size), look.line.weight / PER_INCH));
        put(sheet, arrow, plain(f64::from(mark)));
        put(sheet, arrow_size, plain(f64::from(size)));
    }
    if look.hidden {
        put(sheet, "HideText", plain(1.0));
    }
    let (style, appearance) = lines(graph.routes).cells(graph.layout.is_none().then(|| ranks(graph.direction)));
    put(sheet, "ShapeRouteStyle", plain(style));
    put(sheet, "ConLineRouteExt", plain(appearance));
    if has_path {
        put(sheet, "ConFixedCode", plain(BY_HAND));
    }
    reach
}

/// The two ends of an edge between the nodes `pair`, where the connector is made. `None` when a node is not there.
fn ends(
    nodes: &mut Nodes,
    pair: (usize, usize),
    look: &EdgeLook,
    along: Option<&PagePath>,
    meter: &mut Meter,
) -> Result<Option<(ImportedEnd, ImportedEnd)>, NoMemory> {
    // A loop with no path of the file has its ends on two sides of its node, the begin or the end at its port when it names one.
    if pair.0 == pair.1 && along.is_none() {
        return loop_ends::ends(nodes, pair.0, look, meter);
    }
    let facing = {
        let (Some(tail), Some(head)) = (nodes.places.get(pair.0), nodes.places.get(pair.1)) else { return Ok(None) };
        node::facing(tail, head, pair.0 == pair.1)
    };
    let begin = end(nodes, pair.0, look.tail, along.map_or(facing.0, |path| path.begin), meter)?;
    let finish = end(nodes, pair.1, look.head, along.map_or(facing.1, |path| path.end), meter)?;
    Ok(begin.zip(finish))
}

/// The end `end` of a parted loop, moved to `at`. An end glued to a port would be put back on the other end, so it gets a connection point of its own on node `node` there.
fn moved_to(end: ImportedEnd, at: P, node: usize, nodes: &mut Nodes, meter: &mut Meter) -> Result<ImportedEnd, NoMemory> {
    let glue = match end.glue {
        EndGlue::Point { shape, .. } => nodes.connection_apart(node, at, meter)?.map_or(end.glue, |(index, _)| EndGlue::Point { shape, index }),
        whole @ EndGlue::Whole { .. } => whole,
    };
    Ok(ImportedEnd { glue, at })
}

/// One end at node `node`: at the connection point it is glued to, or at `at` when it is glued to the whole shape.
fn end(nodes: &mut Nodes, node: usize, look: EndLook, at: P, meter: &mut Meter) -> Result<Option<ImportedEnd>, NoMemory> {
    let Some(shape) = nodes.shapes.get(node).map(|shape| shape.id) else { return Ok(None) };
    match look.glue {
        Glue::Whole => Ok(Some(ImportedEnd { glue: EndGlue::Whole { shape }, at })),
        Glue::Point(point) => {
            let found = nodes.connection(node, point, meter)?;
            Ok(found.map(|(index, at)| ImportedEnd { glue: EndGlue::Point { shape, index }, at }))
        }
    }
}
