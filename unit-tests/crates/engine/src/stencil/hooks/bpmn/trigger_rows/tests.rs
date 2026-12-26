use std::collections::BTreeMap;

use super::{TRIGGER_ROWS, taking};

const GENERAL: &str = TRIGGER_ROWS[0];
const START: &str = TRIGGER_ROWS[1];
const INTERMEDIATE: &str = TRIGGER_ROWS[3];

/// What `taking` answers for the rows of `held`, each with the formula it has or none.
fn written(held: &[(&str, Option<&str>)]) -> Vec<&'static str> {
    let held: BTreeMap<&str, Option<&str>> = held.iter().copied().collect();
    taking(|row| held.get(row).map(|formula| formula.map(str::to_owned)))
}

#[test]
fn every_row_the_shape_has_is_written_and_none_that_it_lacks() {
    assert_eq!(written(&TRIGGER_ROWS.map(|row| (row, None))), TRIGGER_ROWS);
    assert_eq!(written(&[(INTERMEDIATE, None), (GENERAL, Some("\"Timer\""))]), [GENERAL, INTERMEDIATE]);
    assert_eq!(written(&[]), Vec::<&str>::new());
}

#[test]
fn a_row_that_names_another_is_left_to_it() {
    let link = "SETATREF(Prop.BpmnTriggerOrResult)";
    assert_eq!(written(&[(GENERAL, None), (START, Some(link))]), [GENERAL]);
    assert_eq!(written(&[(GENERAL, Some("Prop.BpmnTriggerOrResult_Start")), (START, None)]), [START]);
    // A chain ends at the row that names none.
    let chain = [(GENERAL, Some("Prop.BpmnTriggerOrResult_Start")), (START, Some("Prop.BpmnTriggerOrResult_Intermediate")), (INTERMEDIATE, None)];
    assert_eq!(written(&chain), [INTERMEDIATE]);
}

#[test]
fn rows_that_name_each_other_are_all_written() {
    let pair = [
        (GENERAL, Some("Prop.BpmnTriggerOrResult_Start")),
        (START, Some("Prop.BpmnTriggerOrResult")),
        (INTERMEDIATE, Some("Prop.BpmnTriggerOrResult")),
    ];
    assert_eq!(written(&pair), [GENERAL, START]);
    let ring = [
        (GENERAL, Some("Prop.BpmnTriggerOrResult_Start")),
        (START, Some("Prop.BpmnTriggerOrResult_Intermediate")),
        (INTERMEDIATE, Some("Prop.BpmnTriggerOrResult.Value")),
    ];
    assert_eq!(written(&ring), [GENERAL, START, INTERMEDIATE]);
}

/// A formula that names a row the shape lacks, or a row of no trigger, is no link.
#[test]
fn a_formula_that_names_no_trigger_row_of_the_shape_is_written_over() {
    assert_eq!(written(&[(GENERAL, Some("Prop.BpmnTriggerOrResult_End"))]), [GENERAL]);
    assert_eq!(written(&[(GENERAL, Some("Prop.BpmnEventType"))]), [GENERAL]);
}
