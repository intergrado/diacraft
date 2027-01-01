//! What a page shows and the file does not hold: shapes that are no element, elements on hidden layers and the page behind it. A container or a group that is no element is
//! looked through: what stands in it is judged as if it were not there. The flows that the file does not hold are told where they are made.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeType};

use super::notes::Notes;
use super::page_read::PageRead;
use super::shape_words::ShapeWords;
use crate::bpmnfile::written::{Class, Told};
use crate::draw::container::Holders;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::ElementKind;

/// What the shapes of a page are to its process, and what covers them.
pub(super) struct Look {
    /// What each shape of the process is, by its `ID`.
    parts: HashMap<u32, Part>,
    /// What was found of each shape of the page, in drawing order.
    seen: Vec<Seen>,
}

/// What a shape of a page is to the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// An element, a frame or a lane, or a list of them. The file holds one that is shown, or what it stands for.
    Element,
    Flow,
}

/// What the walk of a page finds of one shape.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// Whether it is inside a figure that is judged as a whole.
    is_covered: bool,
    /// Whether something in it is of the process.
    holds_part: bool,
}

impl Look {
    /// Looks at every shape of the page: once upward for what a group holds, and once downward for what covers a shape.
    pub(super) fn of(read: &PageRead<'_>) -> Look {
        let parts = parts_of(read);
        let mut seen = vec![Seen::default(); read.shapes.len()];
        // A group stands before its members, so that the walk upward goes backward.
        for (place, held) in read.shapes.iter().enumerate().rev() {
            let holds = parts.contains_key(&held.shape.id) || seen.get(place).is_some_and(|seen| seen.holds_part);
            if let Some(group) = held.group.filter(|_| holds).and_then(|group| seen.get_mut(group)) {
                group.holds_part = true;
            }
        }
        for (place, held) in read.shapes.iter().enumerate() {
            let of_group = held.group.and_then(|group| Some((seen.get(group).copied()?, read.shapes.get(group)?.shape)));
            let is_covered = of_group.is_some_and(|(group, shape)| {
                group.is_covered || parts.contains_key(&shape.id) || !group.holds_part || shape.kind == ShapeType::Guide
            });
            if let Some(seen) = seen.get_mut(place) {
                seen.is_covered = is_covered;
            }
        }
        Look { parts, seen }
    }

    /// Whether the shape at `place` of the page `read` is judged by itself and is nothing of the process: no element, no flow, no guide, no part of a figure and no group with one of these in it.
    pub(super) fn is_plain(&self, read: &PageRead<'_>, place: usize) -> bool {
        let (Some(held), Some(seen)) = (read.shapes.get(place), self.seen.get(place)) else { return false };
        self.part(read, place).is_none() && !seen.is_covered && !seen.holds_part && held.shape.kind != ShapeType::Guide
    }

    /// What the shape at `place` is to the process. The second of an `ID` that a hostile page repeats is nothing.
    fn part(&self, read: &PageRead<'_>, place: usize) -> Option<Part> {
        let id = read.shapes.get(place)?.shape.id;
        self.parts.get(&id).copied().filter(|_| read.place(id) == Some(place))
    }
}

/// Notes what the page `read`, which is the page `sheet` of those asked for, shows and the file does not hold. `lines` are the plain lines that the file has as flows.
pub(super) fn note(
    reader: &Reader<'_>,
    (read, look): (&PageRead<'_>, &Look),
    lines: &HashSet<u32>,
    holders: &Holders<'_>,
    sheet: usize,
    notes: &mut Notes,
) -> Result<(), Problem> {
    for (place, held) in read.shapes.iter().enumerate() {
        let id = held.shape.id;
        let case = || ShapeWords::new(reader, &held.at).case();
        if look.part(read, place) == Some(Part::Element) && read.is_hidden(id) {
            notes.add((sheet, place), Class::HiddenLeftOut, case());
        }
        let is_first = read.place(id) == Some(place);
        if !look.is_plain(read, place) || (is_first && lines.contains(&id)) {
            continue;
        }
        if held.group.is_none() && holders.is_container(id) && holders.is_flowchart_part(id)? {
            continue;
        }
        notes.add((sheet, place), Class::ShapesLeftOut, case());
    }
    Ok(())
}

/// Counts the background pages that the pages `written` show, each once.
pub(super) fn tell_backgrounds(doc: &Document, written: impl Iterator<Item = u32>, told: &mut Told) {
    let mut known = HashSet::new();
    for page in written {
        for background in doc.background_chain(page) {
            if known.insert(background.id) {
                told.add(Class::BackgroundLeftOut, &background.name);
            }
        }
    }
}

/// What each shape of the process is, by its `ID`. An element of no known kind is none, and so is a pool that is the frame of nothing.
fn parts_of(read: &PageRead<'_>) -> HashMap<u32, Part> {
    let graph = &read.graph;
    let mut parts: HashMap<u32, Part> = graph.flows.iter().map(|flow| (flow.shape, Part::Flow)).collect();
    let elements = graph.elements.iter().filter(|element| !matches!(element.kind, ElementKind::Unknown | ElementKind::Pool));
    parts.extend(elements.map(|element| (element.shape, Part::Element)));
    parts.extend(graph.pools.iter().map(|pool| pool.shape).chain(graph.lanes.iter().map(|lane| lane.shape)).map(|shape| (shape, Part::Element)));
    parts
}
