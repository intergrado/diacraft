use super::*;
use crate::stencil::hooks::taking;

const TYPES: [(&str, &str); 6] = [
    ("Start", "BpmnTriggerOrResult_Start"),
    ("Start (Non-Interrupting)", "BpmnTriggerOrResult_Start"),
    ("Intermediate", "BpmnTriggerOrResult_Intermediate"),
    ("Intermediate (Non-Interrupting)", "BpmnTriggerOrResult_Intermediate"),
    ("Intermediate (Throwing)", "BpmnTriggerOrResult_End_Throwing"),
    ("End", "BpmnTriggerOrResult_End"),
];

/// The thirteen words of a trigger or result.
const WORDS: [&str; 13] = [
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
    "Terminate",
    "Escalation",
];

/// The rows written on a Start event whose general row and typed row hold these formulas.
fn written(general: Option<&str>, typed: Option<&str>) -> Vec<&'static str> {
    taking(|row| match row {
        TriggerPair::GENERAL => Some(general.map(str::to_owned)),
        "BpmnTriggerOrResult_Start" => Some(typed.map(str::to_owned)),
        _ => None,
    })
}

#[test]
fn each_type_of_event_has_the_row_the_window_shows_for_it() {
    for (word, row) in TYPES {
        assert_eq!(TriggerPair::of(word).map(TriggerPair::typed), Some(row), "{word}");
        assert_eq!(TriggerPair::of(&word.to_uppercase()).map(TriggerPair::typed), Some(row), "{word} in capitals");
    }
    for word in ["", "None", "Orbit", "Start (Interrupting)", "End;Start"] {
        assert_eq!(TriggerPair::of(word), None, "`{word}` is no type of event");
    }
}

#[test]
fn both_rows_are_written_but_one_that_follows_the_other_by_its_formula() {
    let both = [TriggerPair::GENERAL, "BpmnTriggerOrResult_Start"];
    assert_eq!(written(None, None), both);
    for link in [
        "Prop.BpmnTriggerOrResult",
        "=prop.bpmntriggerorresult",
        "GUARD(Prop.BpmnTriggerOrResult.Value)",
        "SETATREF(Prop.BpmnTriggerOrResult)",
        "IF(TRUE,Prop.BpmnTriggerOrResult,\"None\")",
    ] {
        assert_eq!(written(None, Some(link)), [TriggerPair::GENERAL], "the typed row holds {link}");
    }
    assert_eq!(written(Some("Prop.BpmnTriggerOrResult_Start"), None), ["BpmnTriggerOrResult_Start"]);
    assert_eq!(written(Some("Prop.BpmnTriggerOrResult_Start"), Some("Prop.BpmnTriggerOrResult")), both, "two that name each other");
}

/// The general row's name begins the typed rows' names, and a text or another shape's cell is no link.
#[test]
fn a_formula_that_names_something_else_is_no_link() {
    let both = [TriggerPair::GENERAL, "BpmnTriggerOrResult_Start"];
    for other in [
        "\"Prop.BpmnTriggerOrResult\"",
        "Prop.BpmnTriggerOrResult_End",
        "Prop.BpmnTriggerOrResult.Label",
        "Sheet.7!Prop.BpmnTriggerOrResult",
        "User.BpmnTriggerOrResult",
        "BpmnTriggerOrResult",
        "Prop.BpmnTriggerOrResult[2]",
        "IF(",
        "",
    ] {
        assert_eq!(written(None, Some(other)), both, "{other}");
    }
}

/// The labels of the Trigger/Result menu of the shape `id`.
fn menu_words(s: &mut crate::Session, id: u64) -> Vec<String> {
    let listed = s.execute("shape.actions", &serde_json::json!({ "id": id })).unwrap();
    let items = listed["items"].as_array().unwrap();
    let menu = items.iter().find(|item| item["label"] == "Trigger/Result").expect("the Trigger/Result menu");
    menu["children"].as_array().unwrap().iter().filter_map(|item| item["label"].as_str().map(str::to_owned)).collect()
}

/// For all six types and thirteen words the table says what the Trigger/Result menu of an event of the type shows.
#[test]
fn the_allowed_triggers_are_the_ones_the_menu_shows_for_each_type() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let drop = serde_json::json!({ "master": "bpmn.intermediate-event", "stencil": "bpmn", "page": 1, "x": 4.0, "y": 4.0 });
    let id = s.execute("shape.drop", &drop).unwrap()["id"].as_u64().unwrap();
    for (kind, _) in TYPES {
        s.execute("shapedata.set", &serde_json::json!({ "id": id, "row": "BpmnEventType", "value": kind })).unwrap();
        let shown = menu_words(&mut s, id);
        assert!(shown.iter().all(|word| WORDS.contains(&word.as_str())), "{kind}: {shown:?}");
        for word in WORDS {
            assert_eq!(TriggerPair::allows(kind, word), shown.iter().any(|label| label == word), "{word} on {kind}");
        }
    }
}

#[test]
fn a_word_is_allowed_in_any_letter_case_and_no_type_of_event_allows_nothing() {
    assert!(TriggerPair::allows("intermediate (throwing)", "MESSAGE"));
    assert!(!TriggerPair::allows("Orbit", "None"));
    assert!(!TriggerPair::allows("Start", "Orbit"));
}
