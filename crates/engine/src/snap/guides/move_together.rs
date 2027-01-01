//! Moving several guides of a page together.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Owner, Shape, ShapeRef, ShapeType, SheetRef};

use super::super::grid::Axis;
use super::super::page::GuideLine;
use super::GuideMoved;
use crate::draw::guard_hold::{Guarded, keeps};
use crate::draw::move_lock::{Held, MoveLock, held_one};
use crate::draw::{Problem, Reader, checked, settle, sheet_refs, units_per_inch, write_length};

/// How far a guide's pin may stand from the place a move would put it, in paper inches, and still have followed it.
const FOLLOWED: f64 = 1.0e-6;

/// The most times the guides that follow others are looked at again, however many follow.
const MAX_ROUNDS: usize = 8;

struct Pin {
    id: u32,
    at: ShapeRef,
    cell: &'static str,
    to: f64,
    follows: bool,
    /// Whether the guide's move lock or a guard holds this axis: the pin is never written.
    held: bool,
    /// Whether it is a `GUARD` that holds it.
    kept: bool,
}

/// Moves the guides `ids` by `(dx, dy)` paper inches, those of `free` both ways and the `lines` across their own direction, writing their pins together and settling the page once. A guide whose pin follows its own formula keeps it; one that
/// is not at its place after a settling is written it, which settles the page again. A pin its lock holds is never written, and is named unless its formula took it there.
pub(super) fn move_together(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    lines: &HashMap<u32, GuideLine>,
    free: &HashSet<u32>,
    offset: (f64, f64),
) -> Result<GuideMoved, Problem> {
    let k = units_per_inch(doc, page);
    let pins = pins_of(doc, page, ids, lines, free, offset)?;
    let moved = pins.iter().any(|pin| !pin.held);
    if moved {
        write_pins(doc, page, &pins, k)?;
    }
    let mut guarded = Guarded::default();
    for pin in pins.iter().filter(|pin| pin.kept && !(pin.follows && arrived(doc, &SheetRef::Shape(pin.at.clone()), pin, k))) {
        guarded.add(pin.id, pin.cell);
    }
    Ok(GuideMoved { moved, locked: held_back(doc, &pins, k), guarded })
}

/// The pins the move would write, each guide's together and in the order of `ids`.
fn pins_of(
    doc: &Document,
    page: u32,
    ids: &[u32],
    lines: &HashMap<u32, GuideLine>,
    free: &HashSet<u32>,
    (dx, dy): (f64, f64),
) -> Result<Vec<Pin>, Problem> {
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let mut places: HashMap<u32, ShapeRef> = HashMap::new();
    if let Some(p) = doc.page(page) {
        for (i, shape) in p.shapes.iter().enumerate() {
            if shape.kind != ShapeType::Guide || shape.del || !wanted.contains(&shape.id) {
                continue;
            }
            if let Ok(i) = u32::try_from(i) {
                places.entry(shape.id).or_insert_with(|| ShapeRef::top(Owner::Page(page), i));
            }
        }
    }
    for id in ids {
        if !places.contains_key(id) {
            return Err(Problem::bad(format!("page {page} has no guide {id}")));
        }
    }
    let k = units_per_inch(doc, page);
    let reader = Reader::new(doc);
    let mut pins: Vec<Pin> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for id in ids {
        if !seen.insert(*id) {
            continue;
        }
        let Some(at) = places.get(id) else { continue };
        let sheet = SheetRef::Shape(at.clone());
        let shape = doc.shape(at).map(|s| s.as_ref());
        // The axes this guide would move on, and by how much.
        let by: [(&'static str, f64); 2] = if free.contains(id) {
            [("PinX", dx), ("PinY", dy)]
        } else {
            match lines.get(id).map(|line| line.axis) {
                Some(Axis::X) => [("PinX", dx), ("PinY", 0.0)],
                Some(Axis::Y) => [("PinX", 0.0), ("PinY", dy)],
                None => continue,
            }
        };
        let (_, axes) = MoveLock::of(&reader, &sheet).hold((by[0].1, by[1].1));
        for ((cell, offset), held) in by.into_iter().zip([axes.x, axes.y]) {
            if offset == 0.0 {
                continue;
            }
            let delta = checked(cell, offset * k)?;
            let to = checked(cell, reader.number(&sheet, cell) + delta)?;
            let kept = keeps(&reader, &sheet, cell);
            pins.push(Pin { id: *id, at: at.clone(), cell, to, follows: follows(shape, cell, &wanted), held: held || kept, kept });
        }
    }
    Ok(pins)
}

/// Writes the pins no lock holds: those that follow nothing first, then, once the page is settled, those of a guide that follows others and did not come to its place.
fn write_pins(doc: &mut Document, page: u32, pins: &[Pin], k: f64) -> Result<(), Problem> {
    let mut moved: Vec<u32> = Vec::new();
    for pin in pins.iter().filter(|pin| !pin.held || pin.follows) {
        if !moved.contains(&pin.id) {
            moved.push(pin.id);
        }
    }
    let before = doc.clone();
    for pin in pins.iter().filter(|pin| !pin.follows && !pin.held) {
        write_length(doc, &SheetRef::Shape(pin.at.clone()), pin.cell, pin.to)?;
    }
    settle(doc, &before, page, &moved, &[])?;
    let following: Vec<&Pin> = pins.iter().filter(|pin| pin.follows && !pin.held).collect();
    // The settling that carries a written pin can move a guide that was right, so those that follow are looked at again after each one: a round for each of them and no more than
    // MAX_ROUNDS, and then one more look, which writes what is still off.
    for _ in 0..=following.len().min(MAX_ROUNDS) {
        if !write_off(doc, page, &following, &moved, k)? {
            break;
        }
    }
    Ok(())
}

/// Whether the pin stands where the move would put it.
fn arrived(doc: &Document, sheet: &SheetRef, pin: &Pin, k: f64) -> bool {
    (Reader::new(doc).number(sheet, pin.cell) - pin.to).abs() <= FOLLOWED * k
}

/// The guides whose locks held them back: each axis a lock held, but where the guide's formula took it to the place all the same.
fn held_back(doc: &Document, pins: &[Pin], k: f64) -> Vec<Held> {
    let mut held = Vec::new();
    for guide in pins.chunk_by(|a, b| a.id == b.id) {
        let back: Vec<&Pin> =
            guide.iter().filter(|pin| pin.held && !pin.kept && !(pin.follows && arrived(doc, &SheetRef::Shape(pin.at.clone()), pin, k))).collect();
        let Some(first) = back.first() else { continue };
        let axes = MoveLock { x: back.iter().any(|pin| pin.cell == "PinX"), y: back.iter().any(|pin| pin.cell == "PinY") };
        held.push(held_one(doc, &first.at, first.id, axes, back.len() == guide.len()));
    }
    held
}

/// Writes every guide of `following` that does not stand at its place, and settles the page when one was. → whether one was.
fn write_off(doc: &mut Document, page: u32, following: &[&Pin], moved: &[u32], k: f64) -> Result<bool, Problem> {
    let before = doc.clone();
    let mut wrote = false;
    for pin in following {
        let sheet = SheetRef::Shape(pin.at.clone());
        if !arrived(doc, &sheet, pin, k) {
            write_length(doc, &sheet, pin.cell, pin.to)?;
            wrote = true;
        }
    }
    if wrote {
        settle(doc, &before, page, moved, &[])?;
    }
    Ok(wrote)
}

/// Whether the cell `cell` of `shape` has a formula that names a sheet and every sheet it names is one of `wanted`.
fn follows(shape: Option<&Shape>, cell: &str, wanted: &HashSet<u32>) -> bool {
    let Some(source) = shape.and_then(|s| s.sheet.cell(cell)).and_then(|c| c.formula.text()) else { return false };
    let refs = sheet_refs(source);
    !refs.is_empty() && refs.iter().all(|(_, _, id)| wanted.contains(id))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/guides/move_together/tests.rs"]
mod tests;
