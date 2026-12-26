//! The rows of Shape Data that each thing the words of draw.io's BPMN palette say is held in, and the values they take.

use diacraft_mxfile::library::bpmn_words::Field;

use super::words::BY_EVENT;

/// The value a row takes: an item of its list, or a truth value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowValue {
    Word(&'static str),
    Truth(bool),
}

/// The row that says what `field` is: the general one of a trigger.
pub(crate) fn row_of(field: Field) -> &'static str {
    match field {
        Field::EventType => "BpmnEventType",
        Field::Trigger => "BpmnTriggerOrResult",
        Field::TaskType => "BpmnTaskType",
        Field::Gateway => "BpmnGatewayType",
        Field::EventBased => "BpmnExclusiveType",
        Field::Marker => "BpmnMarkerVisible",
        Field::Loop => "BpmnLoopType",
        Field::Collapsed => "BpmnActivityType",
        Field::Transaction => "BpmnIsATransaction",
        Field::EventSubProcess => "BpmnBoundaryType",
        Field::AdHoc => "BpmnAdHoc",
        Field::Compensation => "BpmnIsForCompensation",
        Field::DataRole => "BpmnDataRole",
        Field::Collection => "BpmnCollection",
    }
}

/// The rows that `field` with the word `word` writes, each with its value. A trigger is written to the row of the event's type too, which the caller does.
pub(crate) fn writes(field: Field, word: &'static str) -> Vec<(&'static str, RowValue)> {
    let on = word == "TRUE";
    match field {
        Field::EventType | Field::Trigger | Field::TaskType | Field::Gateway | Field::Loop | Field::DataRole => {
            vec![(row_of(field), RowValue::Word(word))]
        }
        Field::Marker | Field::AdHoc | Field::Compensation | Field::Collection => vec![(row_of(field), RowValue::Truth(on))],
        Field::EventBased => vec![(row_of(field), RowValue::Word(BY_EVENT))],
        Field::Collapsed => vec![(row_of(field), RowValue::Word("Sub-Process")), ("BpmnIsCollapsed", RowValue::Truth(true))],
        Field::Transaction if on => vec![(row_of(field), RowValue::Truth(true)), ("BpmnBoundaryType", RowValue::Word("Transaction"))],
        Field::Transaction => vec![(row_of(field), RowValue::Truth(false))],
        Field::EventSubProcess => vec![(row_of(field), RowValue::Word("Event"))],
    }
}
