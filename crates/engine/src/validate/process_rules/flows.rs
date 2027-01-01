//! Flows that say the same.

use std::collections::HashMap;
use std::mem::discriminant;

use diacraft_doc::Page;

use super::Compared;
use super::reads::{ProcessReads, Stop};
use crate::solutions::process::graph::Reached;

/// What an end of a flow is at, as two flows are compared: the element, whichever of its shapes the flow is glued to, else the shape.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Place {
    Element(usize),
    Shape(u32),
}

/// The flows of one kind from one shape to one shape. A default, a conditional and a plain sequence flow are of one kind, and a flow with a loose end is none of these.
pub(super) fn doubled(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    reads.charge(read.graph.flows.len())?;
    let mut groups: HashMap<_, Vec<u32>> = HashMap::new();
    let mut looked_at = 0_usize;
    for flow in read.flows() {
        looked_at = looked_at.saturating_add(1);
        let (Some(from), Some(to)) = (flow.from, flow.to) else { continue };
        if flow.odd_words && !reads.is_kind_known(&read, flow.shape) {
            continue;
        }
        groups.entry((discriminant(&flow.kind), place_of(from), place_of(to))).or_default().push(flow.shape);
    }
    let doubled = groups.into_values().filter(|flows| flows.len() > 1).collect();
    Ok(read.grouped(doubled, looked_at))
}

fn place_of(end: Reached) -> Place {
    end.element.map_or(Place::Shape(end.shape), Place::Element)
}
