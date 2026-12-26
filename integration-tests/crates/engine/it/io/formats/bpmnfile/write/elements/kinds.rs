//! The activities, the events and the gateways.

use super::*;

const TASK_TYPE: &str = "BpmnTaskType";
const TRIGGER: &str = "BpmnTriggerOrResult";

/// One row of the table, or of the loops beside it: the master, the rows of Shape Data that are set, and the kind the file has.
type Row<'r> = (&'r str, &'r [(&'r str, &'r str)], &'r str);

/// Drops a shape for each row, named by its number, and compares what the file has.
fn assert_kinds(rows: &[Row<'_>]) -> (Drawing, Out) {
    let mut d = Drawing::new();
    for (at, (master, words, _)) in rows.iter().enumerate() {
        let id = d.drop(1, master, &at.to_string());
        for (row, word) in *words {
            d.say(1, id, row, word);
        }
    }
    let out = d.export();
    for (at, (master, words, wanted)) in rows.iter().enumerate() {
        assert_eq!(kind(out.node(&at.to_string())), *wanted, "{master} {words:?}");
    }
    (d, out)
}

/// What the drawing `d` says of the kind of the element `name`.
fn told_kind(d: &mut Drawing, name: &str) -> [Value; 3] {
    let told = d.told(1, name);
    ["kind", "task_type", "loop"].map(|key| told[key].clone())
}

/// Each type of activity, of task and of loop.
#[test]
fn v4_each_activity_is_the_element_of_its_kind() {
    let rows: [Row<'_>; 25] = [
        ("task", &[], "task"),
        ("task", &[(TASK_TYPE, "Abstract")], "task"),
        ("task", &[(TASK_TYPE, "a word of no item")], "task"),
        ("task", &[(TASK_TYPE, "Service")], "serviceTask"),
        ("task", &[(TASK_TYPE, "Send")], "sendTask"),
        ("task", &[(TASK_TYPE, "User")], "userTask"),
        ("task", &[(TASK_TYPE, "Manual")], "manualTask"),
        ("task", &[(TASK_TYPE, "Business Rule")], "businessRuleTask"),
        ("task", &[(TASK_TYPE, "Receive")], "receiveTask"),
        ("task", &[(TASK_TYPE, "Instantiating Receive")], "receiveTask instantiate=true"),
        ("task", &[(TASK_TYPE, "Script")], "scriptTask"),
        ("task", &[(TASK_TYPE, "Script"), ("BpmnScript", "x = 1")], "scriptTask [script]"),
        ("task", &[("BpmnScript", "x = 1")], "task"),
        ("sub-process", &[], "subProcess"),
        ("sub-process", &[("BpmnBoundaryType", "Transaction")], "transaction"),
        ("sub-process", &[("BpmnIsATransaction", "TRUE")], "transaction"),
        ("sub-process", &[("BpmnAdHoc", "TRUE")], "adHocSubProcess"),
        ("sub-process", &[("BpmnAdHoc", "TRUE"), ("BpmnAdHocOrdering", "Sequential")], "adHocSubProcess ordering=Sequential"),
        ("sub-process", &[("BpmnBoundaryType", "Event")], "subProcess triggeredByEvent=true"),
        ("expanded-sub-process", &[], "subProcess"),
        ("task", &[("BpmnLoopType", "Standard")], "task [standardLoopCharacteristics]"),
        ("task", &[("BpmnLoopType", "Parallel MultiInstance")], "task [multiInstanceLoopCharacteristics]"),
        ("task", &[("BpmnLoopType", "Sequential MultiInstance")], "task [multiInstanceLoopCharacteristics isSequential=true]"),
        ("task", &[("BpmnIsForCompensation", "TRUE")], "task isForCompensation=true"),
        ("call-activity", &[], "callActivity"),
    ];
    let (mut d, out) = assert_kinds(&rows);
    assert_eq!(out.node("11").child("script").unwrap().text(), "x = 1");
    assert_eq!(out.classes(), [""; 0]);
    let mut again = out.opened();
    for (at, row) in rows.iter().enumerate() {
        let name = at.to_string();
        assert_eq!(told_kind(&mut again, &name), told_kind(&mut d, &name), "{row:?} opened again");
    }
}

/// A call of a type of task that BPMN has a global task for has one of its own.
#[test]
fn v4_a_call_activity_that_is_a_task_calls_a_global_task_of_its_own() {
    for (word, element) in [
        ("User", Some("globalUserTask")),
        ("Manual", Some("globalManualTask")),
        ("Script", Some("globalScriptTask")),
        ("Business Rule", Some("globalBusinessRuleTask")),
        ("Service", None),
        ("None", None),
    ] {
        let mut d = Drawing::new();
        let sign = d.drop(1, "call-activity", "Sign");
        d.say(1, sign, "BpmnActivityType", "Task");
        d.say(1, sign, TASK_TYPE, word);
        let out = d.export();
        let called = out.node("Sign").attr("calledElement");
        let Some(element) = element else {
            assert_eq!(called, None, "{word}");
            continue;
        };
        let task = out.root.child(element).unwrap_or_else(|| panic!("no {element}"));
        assert_eq!((name(task).as_str(), task.attr("id")), ("Sign", called), "{word}");
        assert_eq!(out.classes(), [""; 0], "{word}");
    }
}

/// The definitions of an event with the trigger `word`, as [`kind`] tells them.
fn definitions(word: &str) -> &'static str {
    match word {
        "None" => "",
        "Message" => " [messageEventDefinition]",
        "Timer" => " [timerEventDefinition]",
        "Error" => " [errorEventDefinition]",
        "Escalation" => " [escalationEventDefinition]",
        "Cancel" => " [cancelEventDefinition]",
        "Compensation" => " [compensateEventDefinition]",
        "Conditional" => " [conditionalEventDefinition [condition xsi:type=bpmn:tFormalExpression]]",
        "Link" => " [linkEventDefinition]",
        "Signal" => " [signalEventDefinition]",
        "Terminate" => " [terminateEventDefinition]",
        "Multiple" | "Parallel Multiple" => " [messageEventDefinition, signalEventDefinition]",
        _ => panic!("{word} is no trigger"),
    }
}

/// Each place in the flow with each trigger. A pair that the notation does not draw is written as it is.
#[test]
fn v5_each_event_is_the_element_of_its_place_with_the_definition_of_its_trigger() {
    let places = [
        ("start-event", "Start"),
        ("start-event", "Start (Non-Interrupting)"),
        ("intermediate-event", "Intermediate"),
        ("intermediate-event", "Intermediate (Non-Interrupting)"),
        ("intermediate-event", "Intermediate (Throwing)"),
        ("end-event", "End"),
    ];
    let triggers = [
        "None",
        "Message",
        "Timer",
        "Error",
        "Escalation",
        "Cancel",
        "Compensation",
        "Conditional",
        "Link",
        "Signal",
        "Terminate",
        "Multiple",
        "Parallel Multiple",
    ];
    let mut d = Drawing::new();
    for (master, place) in places {
        for trigger in triggers {
            let id = d.drop(1, master, &format!("{place}, {trigger}"));
            d.say(1, id, "BpmnEventType", place);
            d.say(1, id, TRIGGER, trigger);
        }
    }
    let out = d.export();
    for (_, place) in places {
        for trigger in triggers {
            let element = match (place, trigger) {
                ("Start", _) => "startEvent",
                ("Start (Non-Interrupting)", _) => "startEvent isInterrupting=false",
                ("Intermediate (Throwing)", _) | ("Intermediate" | "Intermediate (Non-Interrupting)", "None") => "intermediateThrowEvent",
                ("End", _) => "endEvent",
                _ => "intermediateCatchEvent",
            };
            let is_catching = !matches!(place, "Intermediate (Throwing)" | "End");
            let parallel = if is_catching && trigger == "Parallel Multiple" { " parallelMultiple=true" } else { "" };
            let event = out.node(&format!("{place}, {trigger}"));
            assert_eq!(kind(event), format!("{element}{parallel}{}", definitions(trigger)), "{place}, {trigger}");
            if let Some(link) = event.child("linkEventDefinition") {
                assert_eq!(name(link), name(event), "a link is found by the name of its event");
            }
        }
    }
    assert_eq!(out.classes(), ["bpmn_write_kind_changed", "bpmn_write_multiple_filled"]);
    assert_eq!(out.noted("bpmn_write_kind_changed").0, 13, "only an attached event can be non-interrupting");
    assert_eq!(out.noted("bpmn_write_multiple_filled").0, 12);
}

/// An event with several triggers says those that it keeps from an opened file.
#[test]
fn v5_an_event_of_several_triggers_says_the_ones_that_it_keeps() {
    for (kept, wanted, filled) in [
        ("Timer;Message", "startEvent [timerEventDefinition, messageEventDefinition]", 0),
        ("timer; nothing ;Multiple;Signal", "startEvent [timerEventDefinition, signalEventDefinition]", 0),
        // One is not several.
        ("Timer", "startEvent [messageEventDefinition, signalEventDefinition]", 1),
    ] {
        let mut d = Drawing::new();
        let start = d.drop(1, "start-event", "Go");
        d.say(1, start, TRIGGER, "Multiple");
        d.keep(&json!({"page": 1, "id": start}), "bpmn_triggers", kept);
        let out = d.export();
        assert_eq!(kind(out.node("Go")), wanted, "{kept}");
        assert_eq!(out.noted("bpmn_write_multiple_filled").0, filled, "{kept}");
    }
}

/// The kinds of gateway, and the marker of the exclusive one.
#[test]
fn v8_each_gateway_is_the_element_of_its_kind() {
    let gateway = "BpmnGatewayType";
    let rows: [Row<'_>; 8] = [
        ("gateway", &[("BpmnMarkerVisible", "FALSE")], "exclusiveGateway"),
        ("gateway", &[("BpmnMarkerVisible", "TRUE")], "exclusiveGateway"),
        ("gateway", &[("BpmnExclusiveType", "Event")], "eventBasedGateway"),
        ("gateway", &[(gateway, "Exclusive Event (Instantiate)")], "eventBasedGateway instantiate=true"),
        ("gateway", &[(gateway, "Parallel Event (Instantiate)")], "eventBasedGateway instantiate=true eventGatewayType=Parallel"),
        ("gateway", &[(gateway, "Inclusive")], "inclusiveGateway"),
        ("gateway", &[(gateway, "Parallel")], "parallelGateway"),
        ("gateway", &[(gateway, "Complex")], "complexGateway"),
    ];
    let (_, out) = assert_kinds(&rows);
    assert_eq!(["0", "1"].map(|name| out.drawn(name).attr("isMarkerVisible")), [Some("false"), Some("true")]);
    assert_eq!(out.classes(), [""; 0]);
}

/// The name is the text a person reads, without blanks round it and with its line ends. The row `BpmnName` is never taken for it.
#[test]
fn the_name_is_the_text_that_the_shape_shows() {
    let mut d = Drawing::new();
    d.drop(1, "task", "  Pay\nnow ");
    let empty = d.drop(1, "gateway", "");
    d.say(1, empty, "BpmnName", "Paid?");
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [task Pay\nnow, exclusiveGateway]"]);
}
