//! The technical details of a file are counted: those that the drawing holds, and those with a form or a reference that leaves them out. One that nothing drawn holds is
//! counted in silence for the question before a file is replaced. A call of something that the file does not have is counted apart.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::notes::class;

use super::{diagram, file, file_with, noted, process, read, shape, told};

/// A task and what stands in it, with its attributes.
fn task(kind: &str, attributes: &str, body: &str) -> String {
    process(&format!(r#"<{kind} id="t" {attributes}>{body}</{kind}>"#))
}

/// An event with the definition `definition`.
fn event(definition: &str) -> String {
    process(&format!(r#"<startEvent id="s" name="Go">{definition}</startEvent>"#))
}

/// The model `body` with a diagram that shows its task `t`.
fn drawn(body: &str) -> String {
    file(&format!("{body}{}", diagram("p", "", &shape("t", (0.0, 0.0, 100.0, 80.0)))))
}

/// The numbers of details that are kept and that are left out, once nothing else but the usual notes is told and none is passed over in silence.
fn details(text: &str) -> (u64, u64) {
    let drawing = read(text);
    let usual = [class::LAYOUT_MADE, class::UNITS_USED, class::DETAILS_KEPT, class::DETAILS_LEFT_OUT];
    assert!(told(&drawing).iter().all(|class| usual.contains(class)), "{:?}: {text}", told(&drawing));
    assert_eq!(drawing.passed_over, 0, "{text}");
    (noted(&drawing, class::DETAILS_KEPT).0, noted(&drawing, class::DETAILS_LEFT_OUT).0)
}

/// Each kind that names, in a file of its own. One that names nothing in the file, or lacks what the schema asks for, is left out.
#[test]
#[expect(clippy::too_many_lines, reason = "a table of test cases")]
fn each_kind_of_detail_is_counted_and_not_told() {
    let one = r#"<process id="p"><task id="t"/></process>"#;
    let root = |body: &str| file(&format!("{body}{one}"));
    let kinds = [
        (
            "data types, of which one names a word of a namespace that nothing declares",
            root(
                r#"<itemDefinition id="i" structureRef="xs:string" xmlns:xs="http://www.w3.org/2001/XMLSchema"/>
                <itemDefinition id="j" itemKind="Physical" structureRef="xsd:string"/>"#,
            ),
            (2, 1),
        ),
        (
            "an interface with its operations",
            root(r#"<interface id="i" name="Billing"><operation id="o" name="Send"><inMessageRef>m</inMessageRef></operation></interface>"#),
            (0, 1),
        ),
        ("a correlation", root(r#"<correlationProperty id="c" name="Number"/>"#), (0, 1)),
        ("a timer's date", event("<timerEventDefinition><timeDate>2026-12-24</timeDate></timerEventDefinition>"), (1, 0)),
        ("a timer's duration", event("<timerEventDefinition><timeDuration>PT1H</timeDuration></timerEventDefinition>"), (1, 0)),
        (
            "the signal that an event names, and its name for it",
            file(r#"<signal id="g" name="Ready"/><process id="p"><startEvent id="s"><signalEventDefinition signalRef="g"/></startEvent></process>"#),
            (2, 0),
        ),
        (
            "the error that an event names",
            file(r#"<error id="g" errorCode="7"/><process id="p"><endEvent id="s"><errorEventDefinition errorRef="g"/></endEvent></process>"#),
            (2, 0),
        ),
        (
            "the number of times and the end of a loop",
            task("task", "", r#"<standardLoopCharacteristics loopMaximum="3" testBefore="true"/>"#),
            (2, 0),
        ),
        (
            "a loop's condition",
            task("task", "", "<standardLoopCharacteristics><loopCondition>again</loopCondition></standardLoopCharacteristics>"),
            (1, 0),
        ),
        (
            "how many at a time",
            task("task", "", "<multiInstanceLoopCharacteristics><loopCardinality>3</loopCardinality></multiInstanceLoopCharacteristics>"),
            (1, 0),
        ),
        ("a service of a task", task("serviceTask", r#"implementation="http://example.com/pay" operationRef="o""#, ""), (1, 1)),
        (
            "assignments, and the ends of their line as the file has them",
            process(
                r#"<task id="t"><dataInputAssociation id="a"><sourceRef>d</sourceRef><targetRef>i</targetRef><transformation>z</transformation>
                <assignment><from>x</from><to>y</to></assignment></dataInputAssociation></task><dataObjectReference id="d"/>"#,
            ),
            (3, 1),
        ),
        ("a process that can be run", file(r#"<process id="p" isExecutable="true"><task id="t"/></process>"#), (1, 0)),
        ("a closed process", file(r#"<process id="p" isClosed="true"><task id="t"/></process>"#), (1, 0)),
        ("how many tokens a task takes and gives", task("task", r#"startQuantity="2" completionQuantity="3""#, ""), (2, 0)),
        (
            "a definition that several events may name, and that this one does",
            file(
                r#"<timerEventDefinition id="d"><timeCycle>R3</timeCycle></timerEventDefinition>
                <process id="p"><startEvent id="s"><eventDefinitionRef>d</eventDefinitionRef></startEvent></process>"#,
            ),
            (2, 0),
        ),
        (
            "who does a task, where no row can say it",
            task("task", "", r#"<performer id="r" name="Clerk"/><potentialOwner id="q"><resourceAssignmentExpression/></potentialOwner>"#),
            (1, 1),
        ),
        ("how an event-based gateway chooses", process(r#"<eventBasedGateway id="g" eventGatewayType="Parallel"/>"#), (1, 0)),
        ("which way a gateway goes", process(r#"<exclusiveGateway id="g" gatewayDirection="Diverging"/>"#), (1, 0)),
        (
            "what an activity takes in",
            task(
                "task",
                "",
                r#"<ioSpecification id="io"><dataInput id="i"/><inputSet><dataInputRefs>i</dataInputRefs></inputSet><outputSet/></ioSpecification>"#,
            ),
            (1, 0),
        ),
        ("the language of a file's expressions", file_with(r#"expressionLanguage="urn:words" name="Orders""#, one), (2, 0)),
    ];
    for (what, text, count) in kinds {
        assert_eq!(details(&text), count, "{what}");
    }
}

/// What the standard means without a word, what is empty, and what every file has.
#[test]
fn what_says_no_more_than_the_element_does_is_no_detail() {
    let ports = r#"<ioSpecification id="io"><dataInput id="a_port"/><inputSet><dataInputRefs>a_port</dataInputRefs></inputSet><outputSet/></ioSpecification>"#;
    let line = r#"<dataInputAssociation id="a"><sourceRef>d</sourceRef><targetRef>a_port</targetRef></dataInputAssociation>"#;
    let language = r#"expressionLanguage="http://www.w3.org/1999/XPath" exporter="Another" exporterVersion="1""#;
    let condition = r#"<condition xsi:type="tFormalExpression" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"/>"#;
    let gateways = [
        r#"<exclusiveGateway id="g" gatewayDirection="Unspecified"/>"#,
        r#"<eventBasedGateway id="h" instantiate="true" eventGatewayType="Parallel"/>"#,
    ];
    for text in [
        file(r#"<process id="p" isExecutable="false" isClosed="0" processType="None"><task id="t"/></process>"#),
        task("task", r#"startQuantity="1" completionQuantity="1""#, ""),
        task("serviceTask", r###"implementation="##WebService""###, ""),
        task("userTask", r###"implementation="##unspecified""###, "<incoming>f</incoming><outgoing>g</outgoing>"),
        task("transaction", r###"method="##Compensate""###, ""),
        task("adHocSubProcess", r#"cancelRemainingInstances="true""#, ""),
        task("task", "", r#"<property id="x"/>"#),
        process(&format!(r#"<task id="t">{ports}{line}</task><dataObjectReference id="d"/>"#)),
        event("<timerEventDefinition/>"),
        event(&format!("<conditionalEventDefinition>{condition}</conditionalEventDefinition>")),
        process(&gateways.concat()),
        file_with(language, r#"<process id="p"><task id="t"/></process>"#),
    ] {
        assert_eq!(details(&text), (0, 0), "{text}");
    }
}

#[test]
fn the_name_of_a_link_is_a_detail_when_the_event_has_another() {
    let link = |event: &str, link: &str| {
        process(&format!(r#"<intermediateCatchEvent id="s" name="{event}"><linkEventDefinition name="{link}"/></intermediateCatchEvent>"#))
    };
    assert_eq!([details(&link("Next", "Next")), details(&link("Next", "Page 2"))], [(0, 0), (1, 0)]);
}

/// A message is a detail while no page shows it, with a shape of its own or as an envelope, and so it is in a file with no diagram.
#[test]
fn a_message_that_no_page_shows_is_a_detail() {
    let model = r#"<message id="M" name="Bill"/><process id="p"><task id="t"/></process>"#;
    assert_eq!(details(&drawn(model)), (1, 0));
    let shown = format!("{model}{}", diagram("p", "", &[shape("t", (0.0, 0.0, 9.0, 9.0)), shape("M", (20.0, 0.0, 9.0, 9.0))].concat()));
    assert_eq!(details(&file(&shown)), (0, 0));
    assert_eq!(details(&file(model)), (1, 0));
}

/// A store of the whole file that a reference stands for is the reference's. Its name is a detail when the reference has another, and not when the drawing has it for the reference, which has
/// none. One that nothing refers to has no home in the drawing.
#[test]
fn a_store_that_nothing_refers_to_is_a_detail() {
    let model = |reference: &str| file(&format!(r#"<dataStore id="d" name="Stock"/><process id="p"><task id="t"/>{reference}</process>"#));
    let drawing = read(&model(""));
    assert_eq!((drawing.passed_over, noted(&drawing, class::DETAILS_KEPT).0), (1, 0));
    assert_eq!(details(&model(r#"<dataStoreReference id="r" dataStoreRef="d"/>"#)), (0, 0));
    assert_eq!(details(&model(r#"<dataStoreReference id="r" name="Shelf" dataStoreRef="d"/>"#)), (1, 0));
}

/// What is counted of the file. The drawing holds the date and the name of the process, so nothing is passed over. The settings of another program and an element
/// that no diagram shows are told, and are no details.
#[test]
fn v26_the_file_that_a_save_would_replace_has_one_detail() {
    let model = r#"<process id="p" name="Proc"><task id="t" o:color="red"/><startEvent id="s"><timerEventDefinition>
        <timeDate>2027-01-01</timeDate></timerEventDefinition></startEvent><task id="u"/></process>"#;
    let shapes = [shape("t", (0.0, 0.0, 100.0, 80.0)), shape("s", (200.0, 20.0, 36.0, 36.0))].concat();
    let drawing = read(&file(&format!("{model}{}", diagram("p", "", &shapes))));
    assert_eq!((drawing.passed_over, noted(&drawing, class::DETAILS_KEPT).0, drawing.said_again), (0, 2, 1));
    assert_eq!(noted(&drawing, class::NOT_DEPICTED), (1, vec!["u"]));
    assert_eq!(noted(&drawing, class::SETTINGS_KEPT), (1, vec!["urn:other"]));
}

/// The direction of a gateway follows its flows, and a process, data and a global task are called after the page, the reference and the call that stand for them. Each counts
/// once, however many shapes hold it. The name of a link is a detail like any other, and nothing of an element that no diagram shows is counted here.
#[test]
fn what_a_file_made_of_the_drawing_says_in_its_own_way_is_counted_apart() {
    let gateway = r#"<exclusiveGateway id="g" gatewayDirection="Diverging"/>"#;
    let data = r#"<dataObject id="d" name="Order"/><dataObjectReference id="a" dataObjectRef="d"/><dataObjectReference id="b" dataObjectRef="d"/>"#;
    let call = r#"<globalTask id="g" name="Post"/><process id="p"><callActivity id="t" name="Send" calledElement="g"/></process>"#;
    let link = r#"<intermediateCatchEvent id="s" name="Next"><linkEventDefinition name="Page 2"/></intermediateCatchEvent>"#;
    for (what, text, count) in [
        ("the direction of a gateway", process(gateway), (1, 1)),
        ("the name of a process", file(r#"<process id="p" name="Orders"><task id="t"/></process>"#), (1, 1)),
        ("the name of a data object with two references", process(data), (1, 1)),
        ("the name of a task that is called, beside its id and that it is called", file(call), (3, 1)),
        ("the name of a link", process(link), (1, 0)),
        ("a gateway that no diagram shows", drawn(&format!(r#"<process id="p"><task id="t"/>{gateway}</process>"#)), (0, 0)),
    ] {
        let drawing = read(&text);
        assert_eq!((noted(&drawing, class::DETAILS_KEPT).0, drawing.said_again), count, "{what}");
        assert_eq!(drawing.passed_over, 0, "{what}");
    }
}

fn calls(drawing: &Drawing) -> (u64, Vec<&str>) {
    (drawing.calls_elsewhere, told(drawing))
}

#[test]
fn a_call_of_what_the_file_does_not_have_is_counted_apart() {
    let text = file_with(
        r#"targetNamespace="urn:t" xmlns:t="urn:t""#,
        r#"<globalTask id="g"/><process id="p"><callActivity id="a" calledElement="g"/><callActivity id="b" calledElement="t:p"/>
        <callActivity id="c"/><callActivity id="d" calledElement="Shipping"/><callActivity id="e" calledElement="o:p"/>
        <callActivity id="f" calledElement="a"/></process>"#,
    );
    let drawing = read(&text);
    assert_eq!(
        calls(&drawing),
        (3, vec![class::LAYOUT_MADE, class::DETAILS_KEPT]),
        "one that is nowhere, one of another file and one that is no process"
    );
    // What each of the five calls, and the id of the global task.
    assert_eq!((drawing.passed_over, noted(&drawing, class::DETAILS_KEPT).0), (0, 6));
}
