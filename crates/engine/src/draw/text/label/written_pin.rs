//! The place of a connector's label whose pin an edit wrote as a cell: it is recorded as a drag of the text block records it, so that the next route leaves the label there.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, SheetRef, Value, WriteOrigin};

use super::{Anchored, PINS, anchor_after_drag, anchor_writes, pin_cell, position_after_drag};
use crate::draw::Problem;
use crate::draw::read::Reader;

/// Records the places of the labels whose `TxtPinX` or `TxtPinY` is among the cells `written`, which `doc` holds already and nothing was routed after. A pin that a formula drives keeps the
/// place its formula gives, and a write that names a row of the label's place itself is that place.
pub(in crate::draw) fn record_written_pins<'a>(
    doc: &mut Document,
    written: impl Iterator<Item = (&'a SheetRef, &'a CellAddr)>,
) -> Result<(), Problem> {
    let (mut pinned, mut seen, mut placed) = (Vec::new(), HashSet::new(), HashSet::new());
    for (sheet, addr) in written {
        if PINS.iter().any(|(name, _)| *addr == CellAddr::direct(name)) {
            if seen.insert(sheet) {
                pinned.push(sheet);
            }
        } else if is_a_place(addr) {
            placed.insert(sheet);
        }
    }
    if pinned.is_empty() {
        return Ok(());
    }
    let writes: Vec<(SheetRef, CellWrite)> = {
        let reader = Reader::new(doc);
        pinned.into_iter().filter(|sheet| !placed.contains(sheet)).flat_map(|sheet| places_of(&reader, sheet)).collect()
    };
    if !writes.is_empty() {
        doc.write_batch(writes)?;
    }
    Ok(())
}

/// Whether the cell at `addr` is one of the rows that hold a label's place.
fn is_a_place(addr: &CellAddr) -> bool {
    Anchored::ROWS.into_iter().chain([super::FRACTION, super::LEFT]).any(|row| *addr == super::user_value(row))
}

/// The rows that put the label of the connector at `sheet` where its pin is; none for a shape that is no connector with such a label.
fn places_of(reader: &Reader<'_>, sheet: &SheetRef) -> Vec<(SheetRef, CellWrite)> {
    let SheetRef::Shape(at) = sheet else { return Vec::new() };
    if !matches!(at.owner, Owner::Page(_)) {
        return Vec::new();
    }
    let has_text = reader.doc().shape(at).is_some_and(|shape| shape.text.is_some());
    if !has_text
        || !reader.is_routed(sheet)
        || PINS.iter().any(|(name, creation)| pin_cell(reader, sheet, name, creation) != Some(CellAddr::direct(name)))
    {
        return Vec::new();
    }
    let pin = (reader.number(sheet, "TxtPinX"), reader.number(sheet, "TxtPinY"));
    if let Some(anchor) = anchor_after_drag(reader, at, sheet, pin) {
        return anchor_writes(sheet, &anchor).collect();
    }
    let rows = position_after_drag(reader, at, sheet, pin).unwrap_or_default();
    let write =
        |(addr, n): (CellAddr, f64)| CellWrite { addr, edit: CellEdit::Value(Value::from_text(&n.to_string())), origin: WriteOrigin::Drawing };
    rows.into_iter().map(|row| (sheet.clone(), write(row))).collect()
}
