//! The text of one shape of a pair is the text of the other one too, in the step that changed it.
//!
//! The rule runs once at the end of an edit, whatever the command. It looks at the shapes whose text the edit changed ([`super::edited`]), asks for the other shape of each once
//! ([`super::partners`]) and gives that shape the characters the edited one shows. The other keeps its own look: all the characters take the format its text starts with. A text is copied once,
//! so the change of the other starts nothing. Where the other is locked, the edit stands and the command's answer says so.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Ext, OdfText, ShapeRef, ShapeType, SheetRef, TextPart};

use super::edited::{Edited, edited};
use super::partner::Partner;
use super::partners::Partners;
use crate::draw::container::swimlane_style::words_on_bars;
use crate::draw::layers::Locks;
use crate::draw::text_edit::{check_text, displayed, kept_over, locks_text, master_text, shown_parts_with, shows_something};
use crate::draw::worked::Worked;
use crate::draw::{Problem, settle_cells_on_pages, shape_mut};
use crate::error::shown;

/// How the words about a pair whose other shape is locked start.
const LOCKED_START: &str = "The matching reference on ";

/// The text that the other shape of a pair gets.
struct Write {
    page: u32,
    at: ShapeRef,
    parts: Vec<TextPart>,
    ext: Ext<OdfText>,
    /// Whether the shape has a text of its master's to override.
    over_master: bool,
    /// Whether these are the first words of the shape.
    first_words: bool,
}

/// What the rule makes of an edit: the texts to write, and the words for the answer.
#[derive(Default)]
struct Plan {
    writes: Vec<Write>,
    said: Vec<String>,
}

/// Gives the other shape of each pair of `doc` the text that the edit from `before` gave the first. → the words about each page that holds a reference which is locked and so kept its text.
pub(crate) fn follow(doc: &mut Document, before: &Document) -> Result<Vec<String>, Problem> {
    let Plan { writes, said } = plan(before, doc);
    if !writes.is_empty() {
        write(doc, writes)?;
    }
    Ok(said)
}

/// Whether `note`, words of a rule that follows an edit, is about a locked reference, which a command's answer has in `says` too.
pub(crate) fn is_about_a_lock(note: &str) -> bool {
    note.starts_with(LOCKED_START)
}

/// The texts to write for the edit from `before` to `doc`.
fn plan(before: &Document, doc: &Document) -> Plan {
    let worked = Worked::new(doc);
    let changed = edited(before, &worked);
    let mut plan = Plan::default();
    if changed.is_empty() {
        return plan;
    }
    let mut partners = Partners::new(&worked);
    let mut locks = Locks::default();
    // The shapes that have the text of their pair: of two that an edit changed, the one on the page that comes first gives its text, and on one page the one with the lower `ID`.
    let mut in_step: HashSet<(u32, u32)> = HashSet::new();
    let mut pages_said: HashSet<u32> = HashSet::new();
    for edit in &changed {
        if in_step.contains(&edit.key()) {
            continue;
        }
        let Some(other) = partners.of_edited(edit.page, &edit.at) else { continue };
        in_step.insert(other.key());
        let Some(write) = write_for(&worked, edit, &other) else { continue };
        if !is_locked(&worked, &mut locks, &other) {
            plan.writes.push(write);
        } else if pages_said.insert(other.page) {
            plan.said.extend(doc.page(other.page).map(|page| locked_words(&page.name)));
        }
    }
    plan
}

/// What gives `other` the text of `edit`. `None` when it shows that text already, and for a shape that cannot hold it: a guide, or a text of a file that no command may write.
fn write_for(worked: &Worked<'_>, edit: &Edited, other: &Partner) -> Option<Write> {
    let shape = worked.document().shape(&other.at)?;
    let was = shown_parts_with(worked, &other.at);
    if shape.kind == ShapeType::Guide || displayed(&was) == edit.text {
        return None;
    }
    if let Err(problem) = check_text(&edit.text) {
        log::warn!("shape {} of page {} keeps its text, though its pair has another: {}", other.id, other.page, problem.message);
        return None;
    }
    Some(Write {
        page: other.page,
        at: other.at.clone(),
        parts: in_own_look(&was, &edit.text),
        ext: shape.text.as_ref().map(|text| text.ext.clone()).unwrap_or_default(),
        over_master: master_text(worked.resolver(), &other.at).is_some_and(|text| shows_something(&text.parts)),
        first_words: !shows_something(&was),
    })
}

/// The parts of a text that shows `text` as plain characters, in the format that the text `was` starts with: the run, the paragraph and the tabs of its first character or field.
fn in_own_look(was: &[TextPart], text: &str) -> Vec<TextPart> {
    let (mut run, mut paragraph, mut tabs) = (None, None, None);
    for part in was {
        match part {
            TextPart::Cp(_) => run = Some(part),
            TextPart::Pp(_) => paragraph = Some(part),
            TextPart::Tp(_) => tabs = Some(part),
            TextPart::Fld { .. } => break,
            TextPart::Chars(chars) if !chars.is_empty() => break,
            _ => {}
        }
    }
    let mut parts: Vec<TextPart> = [run, paragraph, tabs].into_iter().flatten().cloned().collect();
    if !text.is_empty() {
        parts.push(TextPart::Chars(Arc::from(text)));
    }
    parts
}

/// Whether the text of `other` may not be changed: its `LockTextEdit` is on, or it is on a locked layer.
fn is_locked(worked: &Worked<'_>, locks: &mut Locks, other: &Partner) -> bool {
    let sheet = || SheetRef::Shape(other.at.clone());
    let own = worked.number_at(worked.resolver(), &sheet(), &CellAddr::direct("LockTextEdit"));
    own.is_some_and(locks_text)
        || worked.document().shape(&other.at).is_some_and(|shape| matches!(locks.of(worked, other.page, shape, sheet), Ok(Some(_))))
}

/// The words about a locked reference on the page called `page`.
fn locked_words(page: &str) -> String {
    format!(crate::said!("The matching reference on {page} is locked, so its text was not changed."), page = shown(page))
}

/// Writes the texts, and works out once for each page what reads them.
fn write(doc: &mut Document, mut writes: Vec<Write>) -> Result<(), Problem> {
    let was = doc.clone();
    writes.sort_by_key(|write| write.page);
    let mut by_page: Vec<(u32, Vec<(SheetRef, CellAddr)>)> = Vec::new();
    for Write { page, at, parts, ext, over_master, first_words } in writes {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the matching reference went away"))?;
        shape.text = kept_over(parts, ext, || over_master);
        if first_words {
            words_on_bars(doc, page, &at)?;
        }
        let cell = (SheetRef::Shape(at), CellAddr::direct("TheText"));
        match by_page.last_mut().filter(|(last, _)| *last == page) {
            Some((_, cells)) => cells.push(cell),
            None => by_page.push((page, vec![cell])),
        }
    }
    settle_cells_on_pages(doc, &was, by_page)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/off_page/follow/tests.rs"]
mod tests;
