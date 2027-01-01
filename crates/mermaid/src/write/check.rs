//! The proof that a text opens again as the page means it: the reader reads it, and its direction, nodes and links are held to the page's.

use super::Form;
use super::meant::Meant;
use crate::chart::{Flowchart, Node};
use crate::error::{Error, ErrorKind};
use crate::outline;

const UNSAFE: &str = "this page could not be written safely as a Mermaid flowchart";

/// Refuses `text` when the reader does not give back what `meant` holds.
pub(super) fn opens_again(meant: &Meant, text: &str) -> Result<(), Error> {
    let chart = crate::read(text.as_bytes()).map_err(|error| refused(format!("{UNSAFE}: {error}")))?;
    if chart.direction == meant.page.direction && same_nodes(meant, &chart) && same_links(meant, &chart) {
        Ok(())
    } else {
        Err(refused(UNSAFE.to_owned()))
    }
}

fn refused(words: String) -> Error {
    Error { kind: ErrorKind::Unwritable, line: None, words }
}

/// The nodes in the order of the text, with their ids, forms and texts.
fn same_nodes(meant: &Meant, chart: &Flowchart) -> bool {
    let wanted: Vec<usize> = meant.nodes().collect();
    chart.nodes.len() == wanted.len()
        && chart.nodes.iter().zip(wanted).all(|(node, at)| {
            meant
                .page
                .items
                .get(at)
                .zip(meant.labels.get(at))
                .is_some_and(|(item, label)| node.id == item.id && node.label == *label && same_form(node, item.form))
        })
}

fn same_form(node: &Node, form: Form) -> bool {
    match form {
        Form::Subgraph => false,
        Form::Outline(outline) => node.outline == outline,
        Form::Named(name) => {
            let asked = outline::named(name);
            node.outline == asked.outline && node.kept.as_deref() == asked.kept
        }
    }
}

/// The links between nodes, with their ends, lines, marks and texts: a link to a subgraph is left out by the reader.
fn same_links(meant: &Meant, chart: &Flowchart) -> bool {
    let mut places = vec![None; meant.page.items.len()];
    for (place, at) in meant.nodes().enumerate() {
        if let Some(slot) = places.get_mut(at) {
            *slot = Some(place);
        }
    }
    let place = |at: usize| places.get(at).copied().flatten();
    let wanted: Vec<_> = meant.links.iter().filter_map(|wire| Some((place(wire.from)?, place(wire.to)?, wire))).collect();
    chart.links.len() == wanted.len()
        && chart.links.iter().zip(wanted).all(|(link, (from, to, wire))| {
            (link.from, link.to, link.stroke, link.begin, link.end) == (from, to, wire.stroke, wire.begin, wire.end) && *link.label == *wire.label
        })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/write/check/tests.rs"]
mod tests;
