//! What the type of a BPMN event allows of its trigger, and a change of that type: the menu, the Shape Data window, `shapedata.set` and linked data follow this one rule. A trigger
//! that a change of type takes away is kept, and comes back.

use diacraft_doc::{CellAddr, Document, RowKey, SheetRef};

use super::TriggerPair;
use super::kept_trigger::{Keep, keep, kept};
use super::read_row::held;
use super::trigger_rows::written_on;
use crate::draw::actions::{Literal, Local};
use crate::draw::sheet::Write;
use crate::draw::{Problem, require_shape};
use crate::sheetview::Target;
use crate::text::shown;

/// The longest the name of a trigger is shown in a note.
pub(super) const MAX_NAME_SHOWN: usize = 64;

/// What a step does to the trigger of an event.
pub(crate) struct TriggerChange<'a> {
    /// The word every trigger row takes.
    pub takes: &'a str,
    /// What the event keeps.
    pub keep: Keep,
    /// The trigger that the type of event lacks.
    pub lost: Option<&'a str>,
    /// The kept trigger that comes back.
    pub back: Option<&'a str>,
}

/// What becomes of an event's trigger. `retyped` is the type the event is given, `None` where it keeps its type; `chosen` is a trigger that a person or a program gives it, `has` the one it
/// has, and `kept` the one it keeps. A trigger that the given type lacks is kept; a chosen one takes the kept one's place; and an event with no trigger takes the kept one back where
/// the given type has it.
pub(crate) fn trigger_change<'a>(retyped: Option<&str>, chosen: Option<&'a str>, has: &'a str, kept: Option<&'a str>) -> TriggerChange<'a> {
    let trigger = chosen.unwrap_or(has);
    if let Some(name) = retyped.and_then(|kind| lacking(kind, trigger)) {
        return TriggerChange { takes: "None", keep: Keep::Word(name.to_owned()), lost: Some(name), back: None };
    }
    let plain = |keep| TriggerChange { takes: trigger, keep, lost: None, back: None };
    if chosen.is_some() {
        return plain(Keep::Nothing);
    }
    let comes_back = |word: &&str| is_none(trigger) && !is_none(word) && retyped.is_some_and(|kind| TriggerPair::allows(kind, word));
    match kept.filter(comes_back) {
        Some(word) => TriggerChange { takes: word, keep: Keep::Nothing, lost: None, back: Some(word) },
        None => plain(Keep::AsItIs),
    }
}

/// Whether the word of a trigger row says that there is no trigger.
fn is_none(word: &str) -> bool {
    word.trim().is_empty() || word.trim().eq_ignore_ascii_case("None")
}

/// The type of event that a choice of `value` in `cell` gives the shape `id` of `page`, where its trigger has to follow: `None` for any other choice, for the type it has already, and
/// for a shape without the general row of a trigger.
pub(crate) fn retypes(doc: &Document, page: u32, id: u32, cell: Local, value: Literal) -> Result<Option<&'static str>, Problem> {
    let (Local::Prop(TriggerPair::TYPE), Literal::Text(kind)) = (cell, value) else { return Ok(None) };
    let sheet = SheetRef::Shape(require_shape(doc, page, id)?);
    if held(doc, &sheet, TriggerPair::GENERAL).is_none() {
        return Ok(None);
    }
    Ok(held(doc, &sheet, TriggerPair::TYPE).filter(|now| !now.word.eq_ignore_ascii_case(kind)).map(|_| kind))
}

/// Writes the type `kind` to the event `id` of `page` and brings its trigger to it: every trigger row takes the trigger the event has, None where the new type lacks it, or the kept one
/// where that comes back. A row that follows another by its own formula is left to it, one a `GUARD` holds stays, and one the shape lacks is not made. → the sentence of a trigger the
/// type lacks, or of one that is back.
pub(crate) fn retype(doc: &mut Document, page: u32, id: u32, kind: &str) -> Result<Vec<String>, Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let mut writes = vec![write_of(page, id, TriggerPair::TYPE, kind)];
    let mut notes = Vec::new();
    let mut memory = Keep::AsItIs;
    if TriggerPair::of(kind).is_some() {
        let has = held(doc, &sheet, TriggerPair::GENERAL).map(|row| row.word).unwrap_or_default();
        let before = kept(doc, &sheet);
        let change = trigger_change(Some(kind), None, &has, before.as_deref());
        notes.extend(change.lost.map(no_trigger));
        notes.extend(change.back.map(trigger_back));
        for row in written_on(doc, &sheet) {
            if held(doc, &sheet, row).is_some_and(|now| now.word != change.takes && !now.guarded) {
                writes.push(write_of(page, id, row, change.takes));
            }
        }
        memory = change.keep;
    }
    crate::draw::sheet::apply(doc, &writes, true)?;
    keep(doc, &at, &memory)?;
    Ok(notes)
}

/// The sentence that says a type of event lacks the trigger `name`.
pub(crate) fn no_trigger(name: &str) -> String {
    format!(crate::said!("This type of event has no {name} trigger. The trigger is now None."), name = shown(name, MAX_NAME_SHOWN))
}

/// The sentence for the kept trigger `name` that an event has again.
pub(crate) fn trigger_back(name: &str) -> String {
    format!(crate::said!("The trigger is {name} again."), name = shown(name, MAX_NAME_SHOWN))
}

/// `trigger`, where an event of the type `kind` may not have it. A row with no word holds no trigger.
fn lacking<'a>(kind: &str, trigger: &'a str) -> Option<&'a str> {
    (!trigger.trim().is_empty() && !TriggerPair::allows(kind, trigger)).then_some(trigger)
}

/// The write of the word `word` to the value of the row `row` of the shape.
fn write_of(page: u32, id: u32, row: &str, word: &str) -> Write {
    let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
    let text = format!("\"{}\"", word.replace('"', "\"\""));
    Write { target: Target::Shape { id, page: Some(page), master: None }, addr, text, force: false }
}
