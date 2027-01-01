//! The rows of a BPMN shape that go with a row linked data writes.

use diacraft_doc::{Document, SheetRef};

use super::TriggerPair;
use super::choices::{ACTIVITY, not_of_a_task};
use super::event_type::trigger_change;
use super::kept_trigger::{Keep, kept};
use super::read_row::held;
use super::trigger_notes::TriggerNotes;
use super::trigger_rows::{TRIGGER_ROWS, written_on};
use crate::draw::actions::Literal;
use crate::draw::shapedata::Kind;

/// A row that goes with a row linked data writes, and the value it takes.
pub(crate) struct Following {
    pub row: &'static str,
    /// What the value is read as.
    pub kind: Kind,
    pub word: String,
    /// The formula of the row's value, which says where a `SETATREF` sends it.
    pub formula: Option<String>,
}

/// Whether a value of the row `row` of a BPMN shape takes other rows with it: those that hold a trigger, the type of event and the type of activity.
pub(crate) fn concerns(row: &str) -> bool {
    let is_trigger = row.get(..TriggerPair::GENERAL.len()).is_some_and(|head| head.eq_ignore_ascii_case(TriggerPair::GENERAL));
    is_trigger || row.eq_ignore_ascii_case(TriggerPair::TYPE) || row.eq_ignore_ascii_case(ACTIVITY)
}

/// The rows that go with those linked data writes on the shape at `sheet`, the word of a row it writes answered by `given`, in the order they are to be written, and what the event is to
/// keep. A trigger the event's type lacks and one that comes back are counted in `notes`.
pub(crate) fn followed(doc: &Document, sheet: &SheetRef, given: &dyn Fn(&str) -> Option<String>, notes: &mut TriggerNotes) -> (Vec<Following>, Keep) {
    let mut out = Vec::new();
    let keep = event_rows(doc, sheet, given, notes, &mut out);
    if given(ACTIVITY).is_some_and(|word| word.eq_ignore_ascii_case("Task")) && held(doc, sheet, ACTIVITY).is_some() {
        // A row that is linked itself keeps the value of its column.
        let left_alone = |row: &str| given(row).is_none().then(|| held(doc, sheet, row).map(|held| held.word)).flatten();
        for (row, value, _) in not_of_a_task(doc, sheet, &left_alone) {
            let (kind, word) = match value {
                Literal::Text(word) => (Kind::String, word.to_owned()),
                Literal::Bool(on) => (Kind::Boolean, u8::from(on).to_string()),
                Literal::Number(number) => (Kind::Number, number.to_string()),
            };
            out.push(Following { row, kind, word, formula: held(doc, sheet, row).and_then(|held| held.formula) });
        }
    }
    (out, keep)
}

/// The trigger rows of [`followed`]: every other row of a trigger that is given, and the rows of an event whose type is given. Where several trigger rows are given, the one the Shape Data
/// window shows wins, and then the general one.
fn event_rows(doc: &Document, sheet: &SheetRef, given: &dyn Fn(&str) -> Option<String>, notes: &mut TriggerNotes, out: &mut Vec<Following>) -> Keep {
    let Some(now) = held(doc, sheet, TriggerPair::TYPE) else { return Keep::AsItIs };
    let kind = given(TriggerPair::TYPE).unwrap_or_else(|| now.word.clone());
    let changed = !kind.eq_ignore_ascii_case(&now.word);
    let (Some(pair), Some(general)) = (TriggerPair::of(&kind), held(doc, sheet, TriggerPair::GENERAL)) else { return Keep::AsItIs };
    let mut first = [pair.typed(), TriggerPair::GENERAL].into_iter().chain(TRIGGER_ROWS);
    let linked = first.find_map(|row| given(row).map(|word| (row, word)));
    if linked.is_none() && !changed {
        return Keep::AsItIs;
    }
    let chosen = linked.as_ref().map(|(_, word)| word.as_str());
    let remembered = kept(doc, sheet);
    let change = trigger_change(Some(&kind), chosen, &general.word, remembered.as_deref());
    if let Some(name) = change.lost {
        notes.lacked(name);
    }
    if let Some(name) = change.back {
        notes.back(name);
    }
    let source = linked.as_ref().map(|(row, _)| *row);
    for row in written_on(doc, sheet) {
        // The row that gives the trigger is written by the link itself.
        if source == Some(row) {
            continue;
        }
        let Some(before) = held(doc, sheet, row) else { continue };
        let is_given = given(row).is_some();
        // A `GUARD` on the row of another type of event leaves it, and is no value of this event's left.
        let is_shown = row == TriggerPair::GENERAL || row == pair.typed();
        if !is_given && !is_shown && before.guarded {
            continue;
        }
        if is_given || before.word != change.takes {
            out.push(Following { row, kind: Kind::String, word: change.takes.to_owned(), formula: before.formula });
        }
    }
    // A trigger that data gives to an event of the same type is a choice; a type that comes with it takes it away as any change of type does.
    if changed { change.keep } else { Keep::Nothing }
}
