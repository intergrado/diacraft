//! The seven Shape Data rows that hold the trigger or result of a BPMN event, the general one and one for each type of event, and which of them a trigger is written to.

use diacraft_doc::{Document, SheetRef};

use super::TriggerPair;
use super::read_row::held;
use super::trigger_pair::names;

/// The rows that hold a trigger, the general one first.
pub(crate) const TRIGGER_ROWS: [&str; 7] = [
    TriggerPair::GENERAL,
    "BpmnTriggerOrResult_Start",
    "BpmnTriggerOrResult_Start_NonInterrupting",
    "BpmnTriggerOrResult_Intermediate",
    "BpmnTriggerOrResult_Intermediate_NonInterrupting",
    "BpmnTriggerOrResult_End_Throwing",
    "BpmnTriggerOrResult_End",
];

/// [`taking`] of the rows of the shape at `sheet`.
pub(super) fn written_on(doc: &Document, sheet: &SheetRef) -> Vec<&'static str> {
    taking(|row| held(doc, sheet, row).map(|held| held.formula))
}

/// The rows a trigger is written to. `formula` answers the formula of a row's value: `None` for a row the shape lacks, which is never made. A row whose formula names another of the rows is
/// left to it, unless the rows it names lead back to it: two that name each other are both written.
pub(crate) fn taking(formula: impl Fn(&str) -> Option<Option<String>>) -> Vec<&'static str> {
    let formulas = TRIGGER_ROWS.map(formula);
    // Bit `to` of a row's entry: its formula leads to that row.
    let mut leads = [0u8; TRIGGER_ROWS.len()];
    for (entry, text) in leads.iter_mut().zip(&formulas) {
        let Some(Some(text)) = text else { continue };
        for (to, (row, other)) in TRIGGER_ROWS.iter().zip(&formulas).enumerate() {
            if other.is_some() && names(text, row) {
                *entry |= 1 << to;
            }
        }
    }
    follow(&mut leads);
    let leads_back = |at: usize, entry: u8| leads.iter().enumerate().all(|(to, back)| entry & (1 << to) == 0 || *back & (1 << at) != 0);
    let rows = TRIGGER_ROWS.into_iter().zip(&formulas).zip(&leads).enumerate();
    rows.filter(|&(at, ((_, text), &entry))| text.is_some() && leads_back(at, entry)).map(|(_, ((row, _), _))| row).collect()
}

/// Adds to each row's entry the rows that the ones it leads to lead to.
fn follow(leads: &mut [u8; TRIGGER_ROWS.len()]) {
    for via in 0..leads.len() {
        let through = leads.get(via).copied().unwrap_or(0);
        for entry in leads.iter_mut().filter(|entry| **entry & (1 << via) != 0) {
            *entry |= through;
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/hooks/bpmn/trigger_rows/tests.rs"]
mod tests;
