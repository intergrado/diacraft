//! What a choice of a BPMN menu item writes beside the cell it names, what an activity made a Task may not keep, and which kind a flow may not be made.

use diacraft_doc::{Document, SheetRef};

use super::TriggerPair;
use super::read_row::held;
use super::trigger_rows::written_on;
use crate::draw::actions::{Literal, Local};
use crate::draw::{Problem, require_shape};
use crate::solutions::process::flow_gate;
use crate::solutions::process::graph::CONNECTING_TYPE;
use crate::solutions::process::may_join::FlowKind;

/// The row that says what an activity is.
pub(super) const ACTIVITY: &str = "BpmnActivityType";
const BOUNDARY: &str = "BpmnBoundaryType";
const TRANSACTION: &str = "BpmnIsATransaction";

/// Every cell the choice of `value` in `cell` writes on the shape `id` of `page`, with its value: the cell itself, unless it follows another, and what the item also does. A row the
/// shape lacks is not made.
///
/// * A trigger goes to every row that holds it.
/// * Call, chosen on a Task that has it, takes it away; a sub-process keeps it.
pub(crate) fn also_written(doc: &Document, page: u32, id: u32, cell: Local, value: Literal) -> Result<Vec<(Local, Literal)>, Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, page, id)?);
    Ok(match cell {
        Local::Prop(TriggerPair::GENERAL) => trigger_rows(doc, &sheet).into_iter().map(|row| (Local::Prop(row), value)).collect(),
        Local::Prop(BOUNDARY) if value == Literal::Text("Call") && is(doc, &sheet, ACTIVITY, "Task") && is(doc, &sheet, BOUNDARY, "Call") => {
            vec![(cell, Literal::Text("Default"))]
        }
        _ => vec![(cell, value)],
    })
}

/// Asks whether the shape `id` of `page` may take `value` in `cell`: a flow that is to be a sequence flow or a message flow is refused where BPMN allows none between its two shapes.
/// → what is to be noted. Every other choice is free.
pub(crate) fn asked_of_flow(doc: &Document, page: u32, id: u32, cell: Local, value: Literal) -> Result<Vec<String>, Problem> {
    let kind = [FlowKind::Sequence, FlowKind::Message].into_iter().find(|kind| value == Literal::Text(kind.row_word()));
    match kind {
        Some(kind) if cell == Local::Prop(CONNECTING_TYPE) => flow_gate::changed_kind(doc, page, id, kind),
        _ => Ok(Vec::new()),
    }
}

/// Whether the row `row` holds the word `word`, in any letter case.
fn is(doc: &Document, sheet: &SheetRef, row: &str, word: &str) -> bool {
    held(doc, sheet, row).is_some_and(|held| held.word.eq_ignore_ascii_case(word))
}

/// The rows a trigger chosen on the shape is written to: every one that holds it but one that follows another by its own formula. A row of another type of event that a `GUARD` holds is
/// passed over, where a guarded one of the general row and the row of the event's type refuses the choice. A shape without the general row is left to refuse it.
fn trigger_rows(doc: &Document, sheet: &SheetRef) -> Vec<&'static str> {
    if held(doc, sheet, TriggerPair::GENERAL).is_none() {
        return vec![TriggerPair::GENERAL];
    }
    let shown = held(doc, sheet, TriggerPair::TYPE).and_then(|kind| TriggerPair::of(&kind.word)).map(TriggerPair::typed);
    let written = written_on(doc, sheet).into_iter();
    written.filter(|&row| row == TriggerPair::GENERAL || Some(row) == shown || held(doc, sheet, row).is_some_and(|now| !now.guarded)).collect()
}

/// The rows of the activity at `sheet` that hold what a Task has not, each with the value it is to take and whether a `GUARD` holds it: a boundary of Event or Transaction is
/// Default, and the activity is no transaction. `word` answers what a row holds after the step, `None` for a row to be left alone.
pub(crate) fn not_of_a_task(doc: &Document, sheet: &SheetRef, word: &dyn Fn(&str) -> Option<String>) -> Vec<(&'static str, Literal, bool)> {
    let holds = |row: &str, words: &[&str]| word(row).is_some_and(|held| words.iter().any(|w| held.trim().eq_ignore_ascii_case(w)));
    let rows: [(&'static str, &[&str], Literal); 2] =
        [(BOUNDARY, &["Event", "Transaction"], Literal::Text("Default")), (TRANSACTION, &["1", "true", "yes", "on"], Literal::Bool(false))];
    rows.into_iter()
        .filter(|&(row, words, _)| holds(row, words))
        .filter_map(|(row, _, value)| held(doc, sheet, row).map(|held| (row, value, held.guarded)))
        .collect()
}
