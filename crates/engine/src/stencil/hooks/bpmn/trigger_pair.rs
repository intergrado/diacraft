//! The two Shape Data rows of a BPMN event that its trigger or result is read from, and the triggers each type of event may have.
//!
//! The figure and the menu's ticks read the general row, and the Shape Data window shows the row of the event's type. Whatever sets the trigger writes both, and the other rows that hold it
//! with them (`trigger_rows`). The rows are known by their names, which a file of another program may hold as well as DiaCraft's own masters.

/// Each type of event with the triggers and results it may have: those its Trigger/Result menu shows.
const ALLOWED: [(&str, &[&str]); 6] = [
    ("Start", &["None", "Message", "Timer", "Conditional", "Signal", "Multiple", "Parallel Multiple", "Error", "Compensation", "Escalation"]),
    ("Start (Non-Interrupting)", &["None", "Message", "Timer", "Conditional", "Signal", "Multiple", "Parallel Multiple", "Escalation"]),
    (
        "Intermediate",
        &[
            "None",
            "Message",
            "Timer",
            "Conditional",
            "Signal",
            "Multiple",
            "Parallel Multiple",
            "Error",
            "Compensation",
            "Cancel",
            "Link",
            "Escalation",
        ],
    ),
    ("Intermediate (Non-Interrupting)", &["None", "Message", "Timer", "Conditional", "Signal", "Multiple", "Parallel Multiple", "Escalation"]),
    ("Intermediate (Throwing)", &["None", "Message", "Signal", "Multiple", "Compensation", "Link", "Escalation"]),
    ("End", &["None", "Message", "Signal", "Multiple", "Error", "Compensation", "Cancel", "Terminate", "Escalation"]),
];

/// The two rows that the trigger of an event of one type is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TriggerPair {
    /// The row of the event's type, the one the Shape Data window shows.
    typed: &'static str,
}

impl TriggerPair {
    /// The general row, which every event has.
    pub(crate) const GENERAL: &'static str = "BpmnTriggerOrResult";
    /// The row that holds the event's type.
    pub(crate) const TYPE: &'static str = "BpmnEventType";

    /// Whether an event whose `BpmnEventType` holds `kind` may have the trigger or result `trigger`, each in any letter case. A word that is no type of event allows
    /// nothing.
    pub(crate) fn allows(kind: &str, trigger: &str) -> bool {
        let (kind, trigger) = (kind.trim(), trigger.trim());
        ALLOWED.iter().any(|(word, triggers)| word.eq_ignore_ascii_case(kind) && triggers.iter().any(|held| held.eq_ignore_ascii_case(trigger)))
    }

    /// The rows of an event whose `BpmnEventType` holds `word`, in any letter case: `None` for a word that is no type of event.
    pub(crate) fn of(word: &str) -> Option<TriggerPair> {
        let typed = match word.trim().to_ascii_lowercase().as_str() {
            "start" | "start (non-interrupting)" => "BpmnTriggerOrResult_Start",
            "intermediate" | "intermediate (non-interrupting)" => "BpmnTriggerOrResult_Intermediate",
            "intermediate (throwing)" => "BpmnTriggerOrResult_End_Throwing",
            "end" => "BpmnTriggerOrResult_End",
            _ => return None,
        };
        Some(TriggerPair { typed })
    }

    /// The row of the event's type.
    pub(crate) fn typed(self) -> &'static str {
        self.typed
    }
}

/// Whether `formula` reads the value of the Shape Data row `row` of its own sheet (`Prop.<row>` or `Prop.<row>.Value`), anywhere in it. A text that is no formula names nothing.
pub(super) fn names(formula: &str, row: &str) -> bool {
    let Ok(spans) = diacraft_formula::reference_spans(formula) else { return false };
    spans.iter().any(|span| {
        let cell = &span.reference;
        let is = |at: usize, word: &str| cell.path.get(at).is_some_and(|part| part.index.is_none() && part.name.eq_ignore_ascii_case(word));
        cell.qualifiers.is_empty() && is(0, "Prop") && is(1, row) && (cell.path.len() == 2 || cell.path.len() == 3 && is(2, "Value"))
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/hooks/bpmn/trigger_pair/tests.rs"]
mod tests;
