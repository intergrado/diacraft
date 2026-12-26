//! The text annotations of a page in a table: each text and the elements it is joined to.

use std::collections::{HashMap, HashSet};

use diacraft_report::{Run, Table};

use super::content::Telling;
use super::draft::{cell, listed, table_of};
use super::page_read::PageRead;
use super::words::Label;
use crate::solutions::process::graph::{ElementKind, Reached, shown_lines};

/// The annotations of the page, in the order they were added.
pub(super) fn notes(telling: &Telling<'_, '_>, page: &PageRead<'_>) -> Table {
    let elements = page.graph.elements.iter().enumerate();
    let mut notes: Vec<(usize, u32)> =
        elements.filter(|(_, of)| of.kind == ElementKind::Annotation && !page.is_hidden(of.shape)).map(|(element, of)| (element, of.shape)).collect();
    notes.sort_by_key(|(_, shape)| *shape);
    let joined = joined_to(page, &notes);
    let rows = notes.iter().map(|(element, shape)| {
        let mut text = page.place(*shape).map(|at| shown_lines(telling.reader, at)).unwrap_or_default();
        if text.is_empty() {
            text = page.graph.elements.get(*element).map(|of| of.name.clone()).unwrap_or_default();
        }
        let about = joined.get(element).into_iter().flatten().map(|end| page.named(telling.reader, telling.words, *end));
        vec![cell(&text), listed(about.collect::<Vec<Run>>())]
    });
    let header = [Label::Note, Label::About].map(|label| telling.words.of(label));
    table_of(&[2, 1], &header, rows.collect())
}

/// What the flows of the page join each of `notes` to, in the order the flows were added, each once.
fn joined_to(page: &PageRead<'_>, notes: &[(usize, u32)]) -> HashMap<usize, Vec<Reached>> {
    let notes: HashSet<usize> = notes.iter().map(|(element, _)| *element).collect();
    let mut flows: Vec<_> = page.graph.flows.iter().filter(|flow| !page.is_hidden(flow.shape)).collect();
    flows.sort_by_key(|flow| flow.shape);
    let mut joined: HashMap<usize, Vec<Reached>> = HashMap::new();
    let mut known = HashSet::new();
    for (from, to) in flows.into_iter().filter_map(|flow| flow.from.zip(flow.to)) {
        for (end, other) in [(from, to), (to, from)] {
            let Some(note) = end.element.filter(|element| notes.contains(element)) else { continue };
            let other_shape = other.element.and_then(|element| page.graph.elements.get(element)).map_or(other.shape, |of| of.shape);
            if known.insert((note, other_shape)) {
                joined.entry(note).or_default().push(other);
            }
        }
    }
    joined
}
