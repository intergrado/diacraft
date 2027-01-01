//! Which rows of DiaCraft's own say what kind of thing a shape is, and where the file's element is asked instead: what another program changed since the file was written wins.

use super::*;

const TASK: &str = "BpmnTaskType";

/// An element of a process, the row that DiaCraft's extension gives it, and what the row says once the file is open.
struct Case {
    element: &'static str,
    more: &'static str,
    body: &'static str,
    row: (&'static str, &'static str),
    says: &'static str,
}

const fn case(element: &'static str, more: &'static str, body: &'static str, row: (&'static str, &'static str), says: &'static str) -> Case {
    Case { element, more, body, row, says }
}

/// The shape and the rows of an element with the row `row`.
fn opened(of: &Case) -> Opened {
    let Case { element, more, body, row: (name, value), .. } = of;
    let rows = own(&[&format!(r#"name="{name}" value="{value}""#)]);
    let file = format!(
        r#"<bpmn:globalUserTask id="gu"/><bpmn:signalEventDefinition id="sig"/><bpmn:process id="p"><bpmn:task id="host"/><bpmn:{element} id="x" {more}>{rows}{body}</bpmn:{element}></bpmn:process>"#
    );
    open(&defs(&file))
}

fn check(cases: &[Case]) {
    for case in cases {
        let o = opened(case);
        assert_eq!(o.rows("x", [case.row.0]), [case.says], "{} {} {} with {:?}", case.element, case.more, case.body, case.row);
        assert_eq!(o.noted("bpmn_extension_ignored").0, 0, "{}", case.element);
    }
}

/// The type of a task is taken where the element is no task, and between the two words for a task without a mark.
#[test]
fn the_type_of_a_task_is_taken_where_the_element_has_none() {
    check(&[
        case("subProcess", "", "", (TASK, "User"), "User"),
        case("subProcess", r#"triggeredByEvent="true""#, "", (TASK, "Manual"), "Manual"),
        case("transaction", "", "", (TASK, "Service"), "Service"),
        case("adHocSubProcess", "", "", (TASK, "Script"), "Script"),
        case("callActivity", "", "", (TASK, "Service"), "Service"),
        case("callActivity", r#"calledElement="p""#, "", (TASK, "User"), "User"),
        case("callActivity", r#"calledElement="elsewhere""#, "", (TASK, "User"), "User"),
        case("task", "", "", (TASK, "Abstract"), "Abstract"),
        case("task", "", "", (TASK, "None"), "None"),
        // Changed by another program since, or a word that says more than a plain task does.
        case("task", "", "", (TASK, "User"), "None"),
        case("serviceTask", "", "", (TASK, "User"), "Service"),
        case("userTask", "", "", (TASK, "Abstract"), "User"),
        case("callActivity", r#"calledElement="gu""#, "", (TASK, "Service"), "User"),
        // A word that the list of the row lacks.
        case("subProcess", "", "", (TASK, "Juggler"), "None"),
    ]);
}

#[test]
fn a_call_of_nothing_is_the_task_or_the_sub_process_that_it_was() {
    const KIND: &str = "BpmnActivityType";
    check(&[
        case("callActivity", "", "", (KIND, "Sub-Process"), "Sub-Process"),
        case("callActivity", "", "", (KIND, "Task"), "Task"),
        case("callActivity", "", "", (KIND, "Gateway"), "Task"),
        case("callActivity", r#"calledElement="gu""#, "", (KIND, "Sub-Process"), "Task"),
        case("callActivity", r#"calledElement="p""#, "", (KIND, "Task"), "Sub-Process"),
        case("task", "", "", (KIND, "Sub-Process"), "Task"),
        case("subProcess", "", "", (KIND, "Task"), "Sub-Process"),
    ]);
    // The shape has the marks of what it is: a call of a sub-process is a closed one, as one that names a process is.
    let of = |value: &'static str| opened(&case("callActivity", "", "", (KIND, value), ""));
    let rows = ["BpmnActivityType", "BpmnIsCollapsed", "BpmnBoundaryType", TASK];
    assert_eq!(of("Sub-Process").rows("x", rows), ["Sub-Process", "1", "Call", "None"]);
    assert_eq!(of("Task").rows("x", rows), ["Task", "0", "Call", "None"]);
}

/// Where an event stands is taken for one that throws and has no definition, and for a catching one only that it does not interrupt.
#[test]
fn where_an_event_stands_is_taken_where_its_element_cannot_say_it() {
    const KIND: &str = "BpmnEventType";
    const TIMER: &str = "<bpmn:timerEventDefinition/>";
    const SIGNAL: &str = "<bpmn:signalEventDefinition/>";
    const OTHER: &str = "Intermediate (Non-Interrupting)";
    const THROWS: &str = "Intermediate (Throwing)";
    check(&[
        case("intermediateThrowEvent", "", "", (KIND, THROWS), THROWS),
        case("intermediateThrowEvent", "", "", (KIND, "Intermediate"), "Intermediate"),
        case("intermediateThrowEvent", "", "", (KIND, OTHER), OTHER),
        case("intermediateThrowEvent", "", "", (KIND, "Start"), "Intermediate"),
        case("intermediateCatchEvent", "", TIMER, (KIND, OTHER), OTHER),
        // An element that says it itself.
        case("intermediateThrowEvent", "", SIGNAL, (KIND, "Intermediate"), THROWS),
        case("intermediateThrowEvent", "", SIGNAL, (KIND, OTHER), THROWS),
        case("intermediateCatchEvent", "", TIMER, (KIND, THROWS), "Intermediate"),
        case("intermediateCatchEvent", "", TIMER, (KIND, "End"), "Intermediate"),
        case("boundaryEvent", r#"attachedToRef="host""#, TIMER, (KIND, OTHER), "Intermediate"),
        case("boundaryEvent", r#"attachedToRef="host" cancelActivity="false""#, TIMER, (KIND, "Intermediate"), OTHER),
        case("startEvent", "", "", (KIND, "End"), "Start"),
        case("startEvent", "", "", (KIND, "Start (Non-Interrupting)"), "Start"),
        case("endEvent", "", "", (KIND, THROWS), "End"),
    ]);
}

/// An event that throws and has no definition is an intermediate one where the file has no row.
#[test]
fn an_event_that_throws_and_has_no_definition_is_intermediate() {
    let o = open(&process(
        r#"<bpmn:intermediateThrowEvent id="x"/><bpmn:intermediateThrowEvent id="y"><bpmn:messageEventDefinition/></bpmn:intermediateThrowEvent>"#,
    ));
    let rows = ["BpmnEventType", "BpmnTriggerOrResult"];
    assert_eq!((o.rows("x", rows), o.rows("y", rows)), (strings(["Intermediate", "None"]), strings(["Intermediate (Throwing)", "Message"])));
    assert_eq!(o.master(o.of("x")), "Intermediate Event");
}

/// Only a catching event says in BPMN that it waits for all of its triggers.
#[test]
fn all_of_several_triggers_is_taken_for_an_event_that_throws() {
    const TRIGGER: &str = "BpmnTriggerOrResult";
    const TWO: &str = "<bpmn:messageEventDefinition/><bpmn:signalEventDefinition/>";
    const ONE: &str = "<bpmn:messageEventDefinition/>";
    const ALL: &str = "Parallel Multiple";
    check(&[
        case("intermediateThrowEvent", "", TWO, (TRIGGER, ALL), ALL),
        // The list of an end event has no such word.
        case("endEvent", "", TWO, (TRIGGER, ALL), "Multiple"),
        case("intermediateThrowEvent", "", ONE, (TRIGGER, ALL), "Message"),
        case("intermediateThrowEvent", "", TWO, (TRIGGER, "Signal"), "Multiple"),
        case("intermediateCatchEvent", "", TWO, (TRIGGER, ALL), "Multiple"),
        case("intermediateCatchEvent", r#"parallelMultiple="true""#, TWO, (TRIGGER, "Multiple"), ALL),
        case("startEvent", "", "", (TRIGGER, "Timer"), "None"),
        // The row of the type that the event has says the trigger once more, and those of the other types are not read.
        case("startEvent", "", "", ("BpmnTriggerOrResult_Start", "Timer"), "None"),
        case("startEvent", "", "", ("BpmnTriggerOrResult_End", "Error"), "Error"),
    ]);
}

#[test]
fn the_marks_of_a_sub_process_are_taken_where_the_element_has_no_place_for_them() {
    check(&[
        case("task", "", "", ("BpmnAdHoc", "true"), "1"),
        case("userTask", "", "", ("BpmnAdHocOrdering", "Sequential"), "Sequential"),
        case("callActivity", "", "", ("BpmnAdHoc", "true"), "1"),
        case("callActivity", r#"calledElement="p""#, "", ("BpmnAdHocOrdering", "Sequential"), "Sequential"),
        case("transaction", "", "", ("BpmnAdHoc", "true"), "1"),
        case("task", "", "", ("BpmnIsATransaction", "true"), "1"),
        // The order of a sub-process that is not ad hoc, and that one that is ad hoc has the boundary of an event.
        case("subProcess", "", "", ("BpmnAdHocOrdering", "Sequential"), "Sequential"),
        case("subProcess", r#"triggeredByEvent="true""#, "", ("BpmnAdHocOrdering", "Sequential"), "Sequential"),
        case("adHocSubProcess", r#"triggeredByEvent="true""#, "", ("BpmnBoundaryType", "Event"), "Event"),
        // No event starts it any more, for another program has changed that, or the row says another thing.
        case("adHocSubProcess", "", "", ("BpmnBoundaryType", "Event"), "Default"),
        case("adHocSubProcess", r#"triggeredByEvent="true""#, "", ("BpmnBoundaryType", "Transaction"), "Default"),
        // The element of an ad hoc sub-process and that of a transaction say so, and so does a call.
        case("subProcess", "", "", ("BpmnAdHoc", "true"), "0"),
        case("subProcess", "", "", ("BpmnIsATransaction", "true"), "0"),
        case("subProcess", "", "", ("BpmnBoundaryType", "Event"), "Default"),
        case("adHocSubProcess", r#"ordering="Parallel""#, "", ("BpmnAdHocOrdering", "Sequential"), "Parallel"),
        case("transaction", "", "", ("BpmnIsATransaction", "false"), "1"),
        case("task", "", "", ("BpmnBoundaryType", "Call"), "Default"),
        case("callActivity", "", "", ("BpmnBoundaryType", "Default"), "Call"),
    ]);
}

/// What the element or its attributes say of the rest is never taken from the extension.
#[test]
fn what_the_element_says_is_the_elements() {
    check(&[
        case("task", "", "", ("BpmnId", "other"), "x"),
        case("task", "", "<bpmn:documentation>Why</bpmn:documentation>", ("BpmnDocumentation", "Because"), "Why"),
        case("task", "", "", ("BpmnDocumentation", "Because"), ""),
        case("task", "", "", ("BpmnElementType", "Gateway"), "Sub-Process"),
        case("task", "", "<bpmn:standardLoopCharacteristics/>", ("BpmnLoopType", "None"), "Standard"),
        case("task", "", "", ("BpmnIsForCompensation", "true"), "0"),
        case("task", "", "", ("BpmnIsCollapsed", "true"), "0"),
        case("scriptTask", "", "<bpmn:script>a()</bpmn:script>", ("BpmnScript", "b()"), "a()"),
        case("receiveTask", "", "", ("BpmnInstantiate", "true"), "0"),
        case("exclusiveGateway", "", "", ("BpmnGatewayType", "Parallel"), "Exclusive"),
        case("exclusiveGateway", "", "", ("BpmnMarkerVisible", "true"), "0"),
        case("exclusiveGateway", "", "", ("BpmnExclusiveType", "Event"), "Data"),
        case("eventBasedGateway", "", "", ("BpmnExclusiveType", "Data"), "Event"),
        case("parallelGateway", "", "", ("BpmnGatewayType", "Inclusive"), "Parallel"),
        case("dataObjectReference", "", r#"<bpmn:dataState name="paid"/>"#, ("BpmnState", "open"), "paid"),
        case("dataObjectReference", "", "", ("BpmnCollection", "true"), "0"),
        case("textAnnotation", "", "<bpmn:text>Look</bpmn:text>", ("BpmnText", "Away"), "Look"),
    ]);
}

/// A row that this kind of thing does not read is data like a person's own.
#[test]
fn what_the_element_does_not_read_is_kept() {
    check(&[
        case("userTask", "", "", ("BpmnScript", "b()"), "b()"),
        case("userTask", "", "", ("BpmnInstantiate", "true"), "1"),
        case("task", "", "", ("BpmnState", "paid"), "paid"),
        case("task", "", "", ("BpmnGatewayType", "Parallel"), "Parallel"),
        case("dataObjectReference", "", "", ("BpmnDataRole", "Input"), "Input"),
        case("dataObjectReference", "", "", ("BpmnText", "Look"), "Look"),
        case("exclusiveGateway", "", "", ("BpmnCategories", "Red"), "Red"),
    ]);
}

/// By what a gateway chooses and whether it shows its mark are rows of an exclusive one. On another they are not read, and come back.
#[test]
fn the_rows_of_an_exclusive_gateway_are_kept_on_another() {
    for more in ["", r#"instantiate="true""#, r#"instantiate="true" eventGatewayType="Parallel""#] {
        check(&[case("eventBasedGateway", more, "", ("BpmnMarkerVisible", "true"), "1")]);
        check(&[case("eventBasedGateway", more, "", ("BpmnExclusiveType", "Event"), "Event")]);
    }
    for element in ["inclusiveGateway", "parallelGateway", "complexGateway"] {
        check(&[case(element, "", "", ("BpmnExclusiveType", "Event"), "Event"), case(element, "", "", ("BpmnMarkerVisible", "true"), "1")]);
    }
}

/// The kind of a flow is its element's.
#[test]
fn the_kind_of_a_flow_is_never_taken() {
    let rows = own(&[
        r#"name="BpmnConnectingObjectType" value="Association""#,
        r#"name="BpmnConditionType" value="Default""#,
        r#"name="BpmnDirection" value="Both""#,
        r#"name="BpmnCategories" value="Red""#,
    ]);
    let o = open(&process(&format!(
        r#"<bpmn:task id="a"/><bpmn:task id="b"/><bpmn:sequenceFlow id="f" sourceRef="a" targetRef="b">{rows}</bpmn:sequenceFlow><bpmn:sequenceFlow id="g" sourceRef="a" targetRef="b"/>"#
    )));
    let kind = ["BpmnConnectingObjectType", "BpmnConditionType", "BpmnDirection"];
    assert_eq!(o.rows("f", kind), o.rows("g", kind));
    assert_eq!(o.rows("f", ["BpmnCategories"]), ["Red"]);
}
