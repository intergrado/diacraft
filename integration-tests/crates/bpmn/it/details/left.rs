//! What is left out and said: a detail past a limit, the second of two that the schema lets stand alone, and one that needs the prefix `bpmn` for something else.
//! And no value of a detail is ever told.

use diacraft_bpmn::model::{Of, Trigger};
use diacraft_bpmn::notes::class;

use super::{BY, all_words, details, diagram, file, file_with, kept, names, node, noted, process, read, told};

/// Most bytes of one setting or detail, and how many of that size a file may have.
const MOST: usize = 1 << 20;
const AS_LARGE: usize = 8;

const TIMER: Of = Of::Definition { n: 1, kind: Trigger::Timer };

/// An event that waits for `when`.
fn waits(when: &str) -> String {
    format!(r#"<intermediateCatchEvent id="W"><timerEventDefinition>{when}</timerEventDefinition></intermediateCatchEvent>"#)
}

fn date(text: &str) -> String {
    waits(&format!("<timeDate>{text}</timeDate>"))
}

/// A detail as large as one setting may be is kept, and a larger one is left out alone and said.
#[test]
fn bpmndet_v17_a_date_past_the_limit_is_left_out() {
    let most = "x".repeat(MOST.saturating_sub(100));
    let drawing = read(&process(&date(&most)));
    let expected = format!("<details><bpmn:timeDate {BY}>{most}</bpmn:timeDate></details>");
    assert!(details(&node(&drawing, "W").settings, TIMER) == expected);
    assert_eq!((told(&drawing), kept(&drawing)), (vec![class::DETAILS_KEPT], 1));
    let more = date(&"x".repeat(MOST));
    let drawing = read(&process(&format!(r#"{more}<task id="T" startQuantity="2"/>"#)));
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (1, vec!["W: timeDate"]));
    assert!(node(&drawing, "W").settings.parts.is_empty());
    assert_eq!((names(&node(&drawing, "T").settings, Of::Element), kept(&drawing)), (vec!["startQuantity".to_owned()], 1));
}

/// Settings and details share one sum. After 8 MiB of settings there is no room for a date, and with less there is.
#[test]
fn bpmndet_v17_the_settings_of_a_file_leave_no_room_for_a_date() {
    let name = "o:big";
    let task = |at: usize| {
        let text = "x".repeat(MOST.saturating_sub(name.len()));
        format!(r#"<task id="T{at}"><extensionElements><{name}>{text}</{name}></extensionElements></task>"#)
    };
    let with = |count: usize| read(&process(&format!("{}{}", (0..count).map(task).collect::<String>(), date("2027-03-01"))));
    let drawing = with(AS_LARGE);
    assert_eq!((noted(&drawing, class::DETAILS_LEFT_OUT), kept(&drawing)), ((1, vec!["W: timeDate"]), 0));
    assert_eq!(noted(&drawing, class::SETTINGS_TOO_LARGE), (0, Vec::new()), "each of the settings has its room");
    assert!(node(&drawing, "W").settings.parts.is_empty());
    let drawing = with(AS_LARGE.saturating_sub(1));
    assert_eq!((noted(&drawing, class::DETAILS_LEFT_OUT), kept(&drawing)), ((0, Vec::new()), 1));
}

/// The schema lets a timer have one of the three.
#[test]
fn bpmndet_e2_of_two_times_of_a_timer_the_first_is_kept() {
    let drawing = read(&process(&waits("<timeDate>2027-03-01</timeDate><timeCycle>R3/PT1H</timeCycle>")));
    assert_eq!((names(&node(&drawing, "W").settings, TIMER), kept(&drawing)), (vec!["timeDate".to_owned()], 1));
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (1, vec!["W: timeCycle"]));
}

/// The elements of a detail need the prefix `bpmn` for the model.
#[test]
fn bpmndet_e4_a_detail_that_needs_the_prefix_for_something_else_is_left_out() {
    let model = |date: &str, word: &str| {
        let process =
            format!(r#"<process id="p">{}<serviceTask id="T" implementation="{word}"/></process>"#, waits(&format!("<timeDate>{date}</timeDate>")));
        read(&file_with(r#"xmlns:bpmn="urn:other:words""#, &process))
    };
    let drawing = model("bpmn:soon", "bpmn:Post");
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (2, vec!["W: timeDate", "T: implementation"]));
    assert_eq!(kept(&drawing), 0);
    let drawing = model("soon", "Post");
    assert_eq!((noted(&drawing, class::DETAILS_LEFT_OUT), kept(&drawing)), ((0, Vec::new()), 2), "neither uses the prefix");
    assert_eq!(details(&node(&drawing, "W").settings, TIMER), format!("<details><bpmn:timeDate {BY}>soon</bpmn:timeDate></details>"));
}

/// What stands on an element that no diagram shows is no detail of the drawing, and the element is named as before.
#[test]
fn what_an_undrawn_task_takes_in_is_no_detail() {
    let ports = r#"<ioSpecification><dataInput id="i"/><inputSet><dataInputRefs>i</dataInputRefs></inputSet><outputSet/></ioSpecification>"#;
    let model = format!(r#"<process id="p"><subProcess id="S"><task id="T">{ports}</task></subProcess></process>"#);
    let shown = format!("{model}{}", diagram("", "p", &["S"]));
    for (body, class, id) in [(&model, class::SUBPROCESS_CONTENT_HIDDEN, "S"), (&shown, class::NOT_DEPICTED, "T")] {
        let drawing = read(&file(body));
        assert_eq!((told(&drawing), noted(&drawing, class)), (vec![class], (1, vec![id])));
        assert_eq!(drawing.passed_over, 1, "a question before the file is replaced knows of it");
        assert!(node(&drawing, "S").settings.parts.is_empty());
    }
}

/// A note names an element and a place in it, and says nothing of what stands there: not of a detail that is kept, nor of one that names nothing, has another form or is too
/// large. The file that an import names is told by its place, for the open says which files it does not read.
#[test]
fn no_note_says_the_value_of_a_detail() {
    let large = "s3cret ".repeat(MOST >> 2);
    let roots = r#"<import namespace="urn:s3cret" location="types.xsd" importType="urn:s3cret"/><itemDefinition id="I" structureRef="s3cret" itemKind="s3cret"/>
        <message id="M" name="s3cret" itemRef="s3cret"/><interface id="F" name="s3cret" implementationRef="s3cret"/>"#;
    let steps = format!(
        r#"<property id="P" name="s3cret" itemSubjectRef="s3cret"/>
        <serviceTask id="A" name="Pay" implementation="s3cret" operationRef="s3cret" startQuantity="s3cret">
            <documentation id="N" textFormat="text/s3cret">s3cret <b xmlns="urn:s3cret">s3cret</b></documentation>
            <ioSpecification><dataInput id="i" name="s3cret" itemSubjectRef="s3cret"/><inputSet name="s3cret"><dataInputRefs>s3cret</dataInputRefs></inputSet>
            <outputSet/></ioSpecification>
            <multiInstanceLoopCharacteristics behavior="s3cret"><loopCardinality>s3cret</loopCardinality></multiInstanceLoopCharacteristics></serviceTask>
        <scriptTask id="B" scriptFormat="s3cret"><script>s3cret <o:s3cret/></script></scriptTask>
        <startEvent id="C"><messageEventDefinition messageRef="s3cret"/></startEvent>
        <intermediateCatchEvent id="D"><timerEventDefinition><timeDate>s3cret</timeDate><timeCycle>s3cret</timeCycle></timerEventDefinition></intermediateCatchEvent>
        <intermediateCatchEvent id="E"><timerEventDefinition><timeDuration>{large}</timeDuration></timerEventDefinition></intermediateCatchEvent>
        <exclusiveGateway id="G" gatewayDirection="s3cret"/>
        <sequenceFlow id="H" sourceRef="A" targetRef="G" isImmediate="s3cret"><conditionExpression evaluatesToTypeRef="s3cret">s3cret</conditionExpression></sequenceFlow>"#
    );
    let process = format!(r#"<process id="p" name="s3cret" isExecutable="s3cret" definitionalCollaborationRef="s3cret">{steps}</process>"#);
    let drawing = read(&file_with(r#"name="s3cret" expressionLanguage="s3cret""#, &format!("{roots}{process}")));
    assert!(kept(&drawing) > 0 && noted(&drawing, class::DETAILS_LEFT_OUT).0 > 5, "{}", all_words(&drawing));
    assert!(!all_words(&drawing).contains("s3cret"), "{}", all_words(&drawing));
}
