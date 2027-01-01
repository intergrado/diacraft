//! A line guide's pin put where the Size & Position window's X and Y type it (`docs/commands/page.md`, "Guides").

use diacraft_doc::{CellAddr, Document, SheetRef};

use super::{Found, GuideMoved, find_guide};
use crate::draw::guard_hold::Guarded;
use crate::draw::move_lock::{Held, MoveLock, held_one};
use crate::draw::{Problem, Reader, checked, settle, sheet_refs, units_per_inch, write_length};

/// How near two numbers of a pin, in drawing units, are one place.
const SAME: f64 = 1.0e-9;

/// Puts the pin of the line guide `id` at `x` and/or `y` paper inches, an axis left out staying. The axis across the guide moves it, and the shapes
/// held to it follow; the other axis writes the pin and moves nothing on the page. A guide that is neither level nor upright moves by both. An axis that a move lock holds is not written, and an axis whose
/// formula follows other guides is refused rather than written over.
pub(crate) fn move_guide_pin(doc: &mut Document, page: u32, id: u32, (x, y): (Option<f64>, Option<f64>)) -> Result<GuideMoved, Problem> {
    let (path, found) = find_guide(doc, page, id)?;
    if matches!(found, Found::Point(_)) {
        return Err(Problem::bad(format!("guide {id} is a guide point: move it with `x` and `y`")));
    }
    let k = units_per_inch(doc, page);
    let sheet = SheetRef::Shape(path.clone());
    let mut guarded = Guarded::default();
    let (writes, locked) = {
        let reader = Reader::new(doc);
        let mut writes: Vec<(&'static str, f64)> = Vec::with_capacity(2);
        let mut by = (0.0, 0.0);
        for (cell, value, slot) in [("PinX", x, &mut by.0), ("PinY", y, &mut by.1)] {
            let Some(value) = value else { continue };
            let to = checked(cell, checked(cell, value)? * k)?;
            let delta = to - reader.number(&sheet, cell);
            if delta.abs() > SAME {
                *slot = delta;
                writes.push((cell, to));
            }
        }
        let (_, held) = MoveLock::of(&reader, &sheet).hold(by);
        writes.retain(|(cell, _)| !((held.x && *cell == "PinX") || (held.y && *cell == "PinY")));
        writes.retain(|(cell, _)| !guarded.keeps(&reader, &sheet, id, cell));
        for (cell, _) in &writes {
            refuse_followed(&reader, &sheet, id, cell)?;
        }
        let locked: Vec<Held> = held.any().then(|| held_one(doc, &path, id, held, writes.is_empty())).into_iter().collect();
        (writes, locked)
    };
    if writes.is_empty() {
        return Ok(GuideMoved { moved: false, locked, guarded });
    }
    let before = doc.clone();
    for (cell, to) in writes {
        write_length(doc, &sheet, cell, to)?;
    }
    settle(doc, &before, page, &[id], &[])?;
    Ok(GuideMoved { moved: true, locked, guarded })
}

/// A typed place is not written over a formula that has the guide follow other guides (an inner guide of an equal distribution).
fn refuse_followed(reader: &Reader<'_>, sheet: &SheetRef, id: u32, cell: &str) -> Result<(), Problem> {
    let formula = reader.resolver().resolve(sheet, &CellAddr::direct(cell)).and_then(|found| found.formula.cell).and_then(|c| c.formula.text());
    if formula.is_some_and(|text| !sheet_refs(text).is_empty()) {
        return Err(Problem::failed(format!("guide {id} follows other guides by a formula in {cell}, so the typed place is not written over it")));
    }
    Ok(())
}
