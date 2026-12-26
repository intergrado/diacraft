//! The record of an attached event: one row among the connections of the page, and the cells of the event that are glued ([`diacraft_doc::event_glue`]).

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::{Connect, Connects, Document, Resolver, ShapeRef, SheetRef};

use super::handle::{self, addr};
use super::pin_form;
use crate::draw::{page_mut, shape_mut};

/// A row from the pin or the text handle of a shape to a connection point.
pub(super) struct Record {
    pub(super) event: u32,
    pub(super) glue: EventGlue,
}

/// The records of page `page`, the first of each shape, in **one pass over its `Connect` rows**. Nothing is said of what the shapes are.
pub(super) fn on_page(doc: &Document, page: u32) -> Vec<Record> {
    let Some(on) = doc.page(page) else { return Vec::new() };
    let mut seen = HashSet::new();
    let record = |row: &Connect| {
        crate::tally::draw::attached_row_read();
        let glue = EventGlue::of_connect(row)?;
        seen.insert(row.from_sheet).then_some(Record { event: row.from_sheet, glue })
    };
    on.connects.iter().filter_map(record).collect()
}

/// The first record of the shape `event`.
pub(super) fn of_event(doc: &Document, page: u32, event: u32) -> Option<EventGlue> {
    doc.page(page)?.connects.iter().filter(|row| row.from_sheet == event).find_map(EventGlue::of_connect)
}

/// Gives each event of `rows` its row in the place of the first record it has, or after the other rows of the page, and takes its other records away; an event with no row is left with none. The rows of the
/// page are gone through once.
pub(super) fn put_rows(doc: &mut Document, page: u32, mut rows: BTreeMap<u32, Option<Connect>>) {
    if rows.is_empty() {
        return;
    }
    let Some(on) = page_mut(doc, page) else { return };
    let mut all: Vec<Connect> = Vec::with_capacity(on.connects.len().saturating_add(rows.len()));
    for held in on.connects.iter() {
        match rows.get_mut(&held.from_sheet) {
            Some(row) if EventGlue::of_connect(held).is_some() => all.extend(row.take()),
            _ => all.push(held.clone()),
        }
    }
    all.extend(rows.into_values().flatten());
    on.connects = Connects::from_vec(all);
}

/// Takes the glue `glue` out of the cells of the event at `at`: its pin becomes the numbers it shows, or its handle has the place it has on an event that is attached to nothing. The row stays.
pub(super) fn let_go_of(doc: &mut Document, page: u32, at: &ShapeRef, glue: &EventGlue) {
    if !glue.is_by_pin() {
        return free_handle(doc, page, at);
    }
    if let Some(event) = shape_mut(doc, page, &at.path) {
        pin_form::let_go(event, glue.to);
    }
}

/// Gives the handle of the event at `at` the place it has on an event that is attached to nothing.
fn free_handle(doc: &mut Document, page: u32, at: &ShapeRef) {
    let inherits = Resolver::new(doc).inherits(&SheetRef::Shape(at.clone()), &addr("X"));
    if let Some(shape) = shape_mut(doc, page, &at.path) {
        handle::free(&mut shape.counted_sheet(), inherits);
    }
}
