//! What the `Connect` rows of a page say of the ends of its connectors and of the glue of its events, in one pass.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Page;
use diacraft_doc::event_glue::EventGlue;

use super::connector::Reached;

/// The most `Connect` rows read: the first of the page.
const MAX_CONNECT_ROWS: usize = 200_000;

/// The glue of one page.
#[derive(Clone, Debug, Default)]
pub(super) struct Glue {
    /// The shapes the begin and the end of each connector are glued to, by `ID`s. The first row of an end counts.
    ends: HashMap<u32, [Option<u32>; 2]>,
    /// The point that the pin or the text handle of each shape is glued to: its first such row.
    pub(super) held: HashMap<u32, EventGlue>,
    /// The shapes something is glued to that the walk of the page has not met yet.
    wanted: HashSet<u32>,
    /// For each of them that it has met, the nearest BPMN element upward from it, itself included.
    pub(super) reached: HashMap<u32, Option<usize>>,
}

impl Glue {
    pub(super) fn read(page: &Page) -> Glue {
        let mut glue = Glue::default();
        for row in page.connects.iter().take(MAX_CONNECT_ROWS) {
            crate::tally::draw::connect_row_read();
            let cell = row.from_cell.as_deref().unwrap_or_default();
            let is_begin = cell.starts_with("Begin");
            if is_begin || cell.starts_with("End") {
                let [begin, end] = glue.ends.entry(row.from_sheet).or_default();
                (if is_begin { begin } else { end }).get_or_insert(row.to_sheet);
            } else if let Some(held) = EventGlue::of_row(cell, row.to_sheet, row.to_cell.as_deref().unwrap_or_default()) {
                glue.held.entry(row.from_sheet).or_insert(held);
            } else {
                continue;
            }
            glue.wanted.insert(row.to_sheet);
        }
        glue
    }

    /// Notes that the walk of the page meets the shape `id`, and that the nearest element upward from it is `element`. The first shape of an `ID` a hostile page repeats
    /// counts.
    pub(super) fn meet(&mut self, id: u32, element: Option<usize>) {
        if self.wanted.remove(&id) {
            self.reached.insert(id, element);
        }
    }

    /// What the begin and the end of the connector `id` are glued to. An end glued to a shape that is not on the page is loose.
    pub(super) fn ends_of(&self, id: u32) -> [Option<Reached>; 2] {
        let ends = self.ends.get(&id).copied().unwrap_or_default();
        ends.map(|end| end.and_then(|shape| self.reached.get(&shape).map(|element| Reached { element: *element, shape })))
    }
}
