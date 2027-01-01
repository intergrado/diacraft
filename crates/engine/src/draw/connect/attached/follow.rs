//! An attached event stays on its activity: it goes where the activity goes, it keeps its middle when it is given another size, and it is attached to nothing once it is moved off
//! the outline.

use std::collections::HashSet;

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::formula_glue::{pin_point, pin_record};
use diacraft_doc::{Connect, Document, ShapeRef, SheetRef};

use super::pair::{Glue, Pair};
use super::stand::{is_among, is_event, is_pair};
use super::{glue_reach, pin_form, record};
use crate::calc_index::changes_between;
use crate::draw::read::Reader;
use crate::draw::scan::find_named;
use crate::draw::settle::commit;
use crate::draw::{Problem, fields, layers, write_length};

/// What one edit does to one attached event.
struct Step {
    event: u32,
    at: ShapeRef,
    /// How it was attached.
    was: EventGlue,
    /// Whether it goes to another place than the edit left it at, or than it had, where the formulas of its pin took it there.
    is_moved: bool,
    glue: Glue,
}

impl Step {
    /// The event and the row it is given, `None` when its record stays as it is.
    fn row(&self) -> Option<(u32, Option<Connect>)> {
        match &self.glue {
            Glue::Keeps => None,
            Glue::Goes(glue, _) => Some((self.event, Some(pin_record(self.event, glue.target, glue.index.saturating_add(1))))),
            Glue::ComesOff(_) | Glue::IsLoose => Some((self.event, None)),
        }
    }

    /// Writes the cells of the event.
    fn write(&self, doc: &mut Document, page: u32) -> Result<(), Problem> {
        match &self.glue {
            Glue::Keeps | Glue::IsLoose => Ok(()),
            Glue::Goes(glue, pin) => pin_form::write(doc, page, &self.at, (glue, *pin), Some(&self.was)),
            Glue::ComesOff(pin) => {
                record::let_go_of(doc, page, &self.at, &self.was);
                let Some((x, y)) = *pin else { return Ok(()) };
                let sheet = SheetRef::Shape(self.at.clone());
                write_length(doc, &sheet, "PinX", x)?;
                write_length(doc, &sheet, "PinY", y)
            }
        }
    }
}

/// Puts the events attached to the shapes an edit `touched` back in their places on the outlines, once the edit is worked out and before the connectors are routed. `before` is the drawing as the edit
/// found it: the side of the activity and the distance from the side's left or bottom end are read there. An event that the edit moved stays attached while its middle is on the outline, within the
/// distance at which the end of a connector is glued, and comes off otherwise. The page's `Connect` rows are read once, and a page with no such record costs that alone. → the events that moved.
pub(crate) fn follow_attached(doc: &mut Document, before: &Document, page: u32, touched: &[u32]) -> Result<Vec<u32>, Problem> {
    if touched.is_empty() || before.page(page).is_none() {
        return Ok(Vec::new());
    }
    let steps = steps_of(doc, before, page, touched)?;
    if steps.is_empty() {
        return Ok(Vec::new());
    }
    let moved: Vec<u32> = steps.iter().filter(|step| step.is_moved).map(|step| step.event).collect();
    if let Some((id, layer)) = layers::first_locked(doc, page, &moved)? {
        return Err(Problem::bad(layers::follower_words(id, &layer, "moved")));
    }
    if steps.iter().all(|step| matches!(step.glue, Glue::Keeps)) {
        return Ok(moved);
    }
    let was = doc.clone();
    record::put_rows(doc, page, steps.iter().filter_map(Step::row).collect());
    for step in steps {
        step.write(doc, page)?;
    }
    let changes = changes_between(&was, doc, page);
    commit(doc, page, &changes)?;
    fields::refresh_changed(doc, page, &changes.cells);
    Ok(moved)
}

/// What the edit does to each of the attached events of the page that it has to do with.
fn steps_of(doc: &Document, before: &Document, page: u32, touched: &[u32]) -> Result<Vec<Step>, Problem> {
    let records = record::on_page(doc, page);
    let ids: HashSet<u32> = records.iter().flat_map(|record| [record.event, record.glue.to]).collect();
    let now = find_named(doc, page, &ids)?;
    let touched: HashSet<u32> = touched.iter().copied().collect();
    let reader = Reader::new(doc);
    let mut concerned: Vec<(record::Record, &ShapeRef, &ShapeRef)> = Vec::new();
    for record in records {
        let (Some(at), Some(on)) = (now.get(&record.event), now.get(&record.glue.to)) else { continue };
        if (is_among(doc, at, &touched) || is_among(doc, on, &touched)) && is_event(&reader, at) {
            concerned.push((record, at, on));
        }
    }
    if concerned.is_empty() {
        return Ok(Vec::new());
    }
    let (then, old) = (find_named(before, page, &ids)?, Reader::new(before));
    let reach = glue_reach(doc, reader.units_per_inch(page));
    let mut steps = Vec::with_capacity(concerned.len());
    for (record, at, on) in concerned {
        let step = |glue: Glue| Step { event: record.event, at: at.clone(), was: record.glue.clone(), is_moved: false, glue };
        let (holds_now, by_pin) = (doc.shape(at).is_some_and(|event| record.glue.holds(event)), record.glue.is_by_pin());
        let at_then = then.get(&record.event);
        // Change Shape gives an activity another `ID` and leaves it in its place among the shapes.
        let on_then = then.get(&record.glue.to).or_else(|| before.shape(on).map(|_| on));
        // The pin of an event that an edit moves is a number then, and the event may stand on the outline still. A handle that holds another formula was put there.
        let was_pinned = by_pin && at_then.and_then(|at| before.shape(at)).is_some_and(|event| pin_point(event).is_some());
        if !holds_now && !was_pinned {
            steps.extend(is_pair(&reader, at, on).then(|| step(Glue::IsLoose)));
            continue;
        }
        // An event that the edit made stands where the edit put it.
        let (Some(at_then), Some(on_then)) = (at_then, on_then) else { continue };
        if !is_pair(&reader, at, on) {
            // The activity was made something that takes no event, which the pin would go on following.
            let pin = holds_now.then(|| old.pose(&SheetRef::Shape(at_then.clone())).pin);
            steps.extend((by_pin && is_pair(&old, at_then, on_then)).then(|| step(Glue::ComesOff(pin))));
            continue;
        }
        let pair = Pair { glue: &record.glue, old: &old, now: &reader, at: (at_then, at), on: (on_then, on), stands_by_pin: by_pin && holds_now };
        let (is_moved, glue) = pair.after(reach);
        if is_moved || !matches!(glue, Glue::Keeps) {
            steps.push(Step { is_moved, ..step(glue) });
        }
    }
    Ok(steps)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/attached/follow/tests.rs"]
mod tests;
