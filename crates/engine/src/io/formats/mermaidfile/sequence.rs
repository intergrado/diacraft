//! A Mermaid sequence diagram as a drawing: where everything stands is worked out first (`plan`), then its shapes are made from back to
//! front and the page is fitted round them. No router runs. Boxes, highlights and lifetimes are counted and their rows kept.

mod bars;
mod columns;
mod frames;
mod guards;
mod lifelines;
mod maker;
mod messages;
mod notes;
mod plan;
mod rows;
mod title;
mod widths;

use std::sync::Arc;

use diacraft_doc::{Connects, Document};
use diacraft_mermaid::notes::class;
use diacraft_mermaid::{Notes, Sequence, Step};

use maker::{Made, Maker};

use super::words::PAGE_FIT;
use crate::draw::page_mut;
use crate::graphpage::arrange::{Drawn, MARGIN, fit, to_margins, within, work_out};
use crate::graphpage::instances::Unmade;
use crate::graphpage::lettering::{Letters, Ruler, paragraphs};
use crate::graphpage::{NoMemory, blank};
use crate::import::Imported;

/// The place of the first lifeline across the page before the drawing is moved to its margins, in inches.
const START: f64 = 1.0;

/// The drawing of `sequence`, read from the file called `file_name`, within `room` bytes.
pub(super) fn drawing(mut sequence: Sequence, file_name: &str, room: u64) -> Result<(Document, Imported), Unmade> {
    let mut notes = std::mem::take(&mut sequence.notes);
    count_undrawn(&sequence, &mut notes);
    let mut doc = blank(sequence.participants.is_empty())?;
    let page = doc.pages.get(0).map(|page| page.id).ok_or(NoMemory)?;
    super::describe(&mut doc, page, sequence.title.as_deref(), sequence.description.as_deref())?;
    let made = shapes(&sequence, &mut doc, page, room)?;
    drop(sequence);
    notes.count(class::END_NOT_GLUED, made.unglued);
    let drawn = Drawn { texts: made.texts, ..Drawn::default() };
    let held = page_mut(&mut doc, page).ok_or(NoMemory)?;
    made.shapes.into_iter().for_each(|shape| held.push_shape(Arc::new(shape)));
    held.connects = Connects::from_vec(made.glue);
    crate::draw::give_letter_languages(&mut doc, |_, _| true);
    let why = arrange(&mut doc, page, &drawn, room)?.map(|why| format!("{PAGE_FIT}{why}"));
    let imported = Imported::of_notes(file_name, &notes, why.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    Ok((doc, imported))
}

/// Plans `sequence` and makes its shapes, from the frames at the back to the title in front.
fn shapes(sequence: &Sequence, doc: &mut Document, page: u32, room: u64) -> Result<Made, Unmade> {
    let mut ruler = Ruler::new();
    let plan = plan::of(sequence, &mut |text, points| ruler.size(&paragraphs(text), &Letters { size: points, ..Letters::USUAL }));
    let mut maker = Maker::new(doc, page, room, (START, plan.foot + plan.head + START))?;
    frames::make(&mut maker, doc, page, sequence, &plan, &mut ruler)?;
    let lifelines = lifelines::make(&mut maker, doc, sequence, &plan)?;
    let bars = bars::make(&mut maker, doc, &plan, &lifelines)?;
    notes::make(&mut maker, doc, sequence, &plan)?;
    let held = messages::Held { lifelines: &lifelines, bars: &bars };
    messages::make(&mut maker, doc, sequence, &plan, &held, &mut ruler)?;
    title::make(&mut maker, sequence, &plan, &mut ruler)?;
    Ok(maker.made())
}

/// Counts what the drawing does not show yet: boxes, highlights and the lives of participants.
fn count_undrawn(sequence: &Sequence, notes: &mut Notes) {
    for group in &sequence.groups {
        notes.add(class::BOX_UNDRAWN, &group.label);
    }
    for step in &sequence.steps {
        if matches!(step, Step::Highlight(_)) {
            notes.count(class::HIGHLIGHT_UNDRAWN, 1);
        }
    }
    for participant in &sequence.participants {
        if participant.created_by.is_some() || participant.destroyed_by.is_some() {
            notes.add(class::LIFETIME_IGNORED, &participant.id);
        }
    }
}

/// Works every value of `page` out, moves the drawing to its margins and fits the page round it. → why a page that was not fitted was left as it was.
fn arrange(doc: &mut Document, page: u32, drawn: &Drawn, room: u64) -> Result<Option<String>, NoMemory> {
    if doc.page(page).is_none_or(|page| page.shapes.is_empty()) {
        return Ok(None);
    }
    within(doc, room, |doc| {
        work_out(doc, page)?;
        to_margins(doc, page, drawn, MARGIN);
        Some(fit(doc, page, drawn, MARGIN).err())
    })
}
