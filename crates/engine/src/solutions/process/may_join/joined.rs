//! What an end of a flow is at.

use diacraft_doc::{Document, ShapeRef};

use super::fresh::Fresh;
use crate::draw::{Problem, require_shape};
use crate::solutions::process::graph::ProcessGraph;

/// What an end of a flow is at, for the question whether BPMN allows the flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Joined {
    /// An element of the page, in `ProcessGraph::elements`.
    Element(usize),
    /// A shape that the same command is about to make.
    Fresh(Fresh),
    /// A shape that is no BPMN element.
    Plain,
    /// No shape: the end is glued to nothing.
    Loose,
}

impl Joined {
    /// What an end that is glued to the shape `id` of the page `page` of `doc` is at, where `graph` is what that page holds: the nearest BPMN element upward from the shape, itself
    /// included. A shape that is not on the page is refused in words.
    pub(crate) fn of_shape(graph: &ProcessGraph, doc: &Document, page: u32, id: u32) -> Result<Joined, Problem> {
        let at = require_shape(doc, page, id)?;
        let mut upward = (1..=at.path.len()).rev().filter_map(|length| {
            let path = at.path.get(..length)?.to_vec();
            doc.shape(&ShapeRef { owner: at.owner, path }).map(|shape| shape.id)
        });
        let element = upward.find_map(|id| graph.elements.iter().position(|element| element.shape == id));
        Ok(element.map_or(Joined::Plain, Joined::Element))
    }
}
