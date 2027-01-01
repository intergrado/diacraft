//! What the `Connect` rows of a page say of the ends of its connectors and of the glue of its events, in one pass; and what the rows of a master say of the ends of the lines of an
//! instance of it. A drop writes no row of the page for them: the glue stands in the master.

use std::collections::{HashMap, HashSet};

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::{Owner, Page, Rebind, ShapeRef, SheetRef};

use super::connector::Reached;
use crate::draw::Reader;

/// The most `Connect` rows read: the first of the page, and then those of the masters of its instances.
const MAX_CONNECT_ROWS: usize = 200_000;

/// How far off the box of its shape, in paper inches, the end of a line of a master may stand and still be on it.
const SLACK: f64 = 0.01;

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
    /// How many `Connect` rows may still be read.
    left: usize,
}

impl Glue {
    pub(super) fn read(page: &Page) -> Glue {
        let mut glue = Glue { left: MAX_CONNECT_ROWS, ..Glue::default() };
        for row in page.connects.iter().take(MAX_CONNECT_ROWS) {
            crate::tally::draw::connect_row_read();
            glue.left = glue.left.saturating_sub(1);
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

    /// Reads the rows of the master `master` for the instance at `instance`, which the walk of the page has come to and whose members it has not met yet: each row that glues an
    /// end of a line to a shape, both of them members, counts where the page has no row for that end and the end is still on the shape.
    pub(super) fn of_master(&mut self, reader: &Reader<'_>, master: u32, instance: &ShapeRef) {
        let Some(of) = reader.resolver().master(master).filter(|of| !of.connects.is_empty()) else { return };
        let rebind = Rebind { instance: instance.clone(), master };
        for row in of.connects.iter().take(self.left) {
            crate::tally::draw::connect_row_read();
            self.left = self.left.saturating_sub(1);
            let cell = row.from_cell.as_deref().unwrap_or_default();
            let is_begin = cell.starts_with("Begin");
            if !is_begin && !cell.starts_with("End") {
                continue;
            }
            let at = |sheet: u32| reader.resolver().rebind(&rebind, sheet);
            let id = |at: &ShapeRef| reader.resolver().shape(at).map(|shape| shape.id);
            let (Some(line), Some(to)) = (at(row.from_sheet), at(row.to_sheet)) else { continue };
            let (Some(from), Some(target)) = (id(&line), id(&to)) else { continue };
            let slot = usize::from(!is_begin);
            let held = self.ends.get(&from).and_then(|ends| ends.get(slot)).copied().flatten();
            if held.is_none() && is_on(reader, &line, is_begin, &to) {
                if let Some(end) = self.ends.entry(from).or_default().get_mut(slot) {
                    *end = Some(target);
                }
                self.wanted.insert(target);
            }
        }
    }

    /// What the begin and the end of the connector `id` are glued to. An end glued to a shape that is not on the page is loose.
    pub(super) fn ends_of(&self, id: u32) -> [Option<Reached>; 2] {
        let ends = self.ends.get(&id).copied().unwrap_or_default();
        ends.map(|end| end.and_then(|shape| self.reached.get(&shape).map(|element| Reached { element: *element, shape })))
    }
}

/// Whether the end of the line at `line`, its begin or its end, is on the box of the shape at `to`. A drop gives the line plain numbers, so that an end that was moved off its shape since is
/// no end glued to it. A line has no box to stand on, and its glue holds.
fn is_on(reader: &Reader<'_>, line: &ShapeRef, is_begin: bool, to: &ShapeRef) -> bool {
    let target = SheetRef::Shape(to.clone());
    if reader.is_one_d(&target) {
        return true;
    }
    let (x, y) = if is_begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
    let sheet = SheetRef::Shape(line.clone());
    let end = reader.parent_to_page(line, (reader.number(&sheet, x), reader.number(&sheet, y)));
    let (x, y) = reader.pose(&target).down(reader.point_from_page(to, end));
    // The scale is that of the page: the sheet of a shape holds none.
    let units = if let Owner::Page(page) = to.owner { reader.units_per_inch(page) } else { 1.0 };
    let slack = SLACK * units;
    let within = |at: f64, size: f64| at >= -slack && at <= size + slack;
    within(x, reader.number(&target, "Width")) && within(y, reader.number(&target, "Height"))
}
