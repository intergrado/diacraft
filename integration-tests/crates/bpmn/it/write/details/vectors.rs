//! The first vector and the smaller ones: what stands where in the file.

use super::super::make::{file, page};
use super::super::model::{Collaboration, Common, Expression, Participant, Plane};
use super::*;

const TYPES: &str = "http://example.com/types";

/// The first vector as it is saved. `SPACES` stands for the namespaces that every file declares.
const FIRST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions SPACES xmlns="http://example.com/pay" xmlns:ty="http://example.com/types" id="Defs" targetNamespace="http://example.com/pay" exporter="DiaCraft" exporterVersion="0.3.1" expressionLanguage="http://www.w3.org/TR/xpath20/">
  <bpmn:import namespace="http://example.com/types" location="types.xsd" importType="http://www.w3.org/2001/XMLSchema"/>
  <bpmn:itemDefinition id="Item" structureRef="ty:Order"/>
  <bpmn:message id="Msg" name="Order paid" itemRef="Item"/>
  <bpmn:process id="Proc" name="Ship an order" isExecutable="true">
    <bpmn:startEvent id="S" name="Paid">
      <bpmn:outgoing>F1</bpmn:outgoing>
      <bpmn:messageEventDefinition id="S_definition" messageRef="Msg"/>
    </bpmn:startEvent>
    <bpmn:exclusiveGateway id="G" default="F3" gatewayDirection="Diverging">
      <bpmn:incoming>F1</bpmn:incoming>
      <bpmn:outgoing>F2</bpmn:outgoing>
      <bpmn:outgoing>F3</bpmn:outgoing>
    </bpmn:exclusiveGateway>
    <bpmn:intermediateCatchEvent id="W" name="Wait">
      <bpmn:incoming>F2</bpmn:incoming>
      <bpmn:outgoing>F4</bpmn:outgoing>
      <bpmn:timerEventDefinition id="W_definition">
        <bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>
      </bpmn:timerEventDefinition>
    </bpmn:intermediateCatchEvent>
    <bpmn:serviceTask id="T" name="Ship" implementation="http://example.com/ship">
      <bpmn:incoming>F3</bpmn:incoming>
      <bpmn:incoming>F4</bpmn:incoming>
    </bpmn:serviceTask>
    <bpmn:sequenceFlow id="F1" sourceRef="S" targetRef="G"/>
    <bpmn:sequenceFlow id="F2" sourceRef="G" targetRef="W">
      <bpmn:conditionExpression xsi:type="bpmn:tFormalExpression" evaluatesToTypeRef="ty:Flag">total &gt; 100</bpmn:conditionExpression>
    </bpmn:sequenceFlow>
    <bpmn:sequenceFlow id="F3" sourceRef="G" targetRef="T"/>
    <bpmn:sequenceFlow id="F4" sourceRef="W" targetRef="T"/>
  </bpmn:process>
"#;

const SPACES: &str = r#"xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0" xmlns:diacraft="urn:app.diacraft:extension" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;

/// The file of the first vector, as a drawing gives it.
pub fn first() -> File {
    let paid = told(1, Position::Start, Trigger::Message, r#"<details messageRef="Msg"/>"#, &[("Msg", 0)]);
    let way = with(node(2, "", NodeKind::Gateway(Gateway::Exclusive)), Of::Element, r#"<details gatewayDirection="Diverging"/>"#, &[]);
    let date = r#"<details><bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate></details>"#;
    let wait = told(3, Position::Intermediate, Trigger::Timer, date, &[]);
    let service = make::activity(Work::Task { task: Task::Service, script: text("") });
    let ship = with(node(4, "Ship", service), Of::Element, r#"<details implementation="http://example.com/ship"/>"#, &[]);
    let mut content = Scope { nodes: vec![paid, way, wait, ship], ..Scope::default() };
    for (step, name) in content.nodes.iter_mut().zip(["Paid", "", "Wait", "Ship"]) {
        step.common.name = text(name);
    }
    content.nodes[1].default = Some(key(13));
    content.flows = vec![flow(11, 1, 2), flow(12, 2, 3), flow(13, 2, 4), flow(14, 3, 4)];
    content.flows[1].condition = Some(Expression { text: text("total > 100"), language: text("") });
    let flag = format!("<details xmlns:ty=\"{TYPES}\" evaluatesToTypeRef=\"ty:Flag\"/>");
    content.flows[1].common.settings = held(vec![details(Of::Condition, &flag)], &[]);
    let mut file = one_process(content);
    file.namespace = Some(text("http://example.com/pay"));
    let ids = [(1, "S"), (2, "G"), (3, "W"), (4, "T"), (11, "F1"), (12, "F2"), (13, "F3"), (14, "F4")];
    file.kept = ids.map(|(shape, id)| (key(shape), text(id))).to_vec();
    file.kept.extend([(Key::Definitions, text("Defs")), (Key::PageProcess(1), text("Proc")), (Key::Diagram(1), text("Dia"))]);
    file.pages[0].settings = held(vec![details(Of::Process, r#"<details name="Ship an order" isExecutable="true"/>"#)], &[]);
    let import = format!("<bpmn:import namespace=\"{TYPES}\" location=\"types.xsd\" importType=\"http://www.w3.org/2001/XMLSchema\"/>");
    let whole = format!("<details expressionLanguage=\"http://www.w3.org/TR/xpath20/\">{import}</details>");
    file.settings = held(vec![details(Of::Element, &whole)], &[]);
    file.roots = vec![
        rooted(r#"<bpmn:message id="Msg" name="Order paid" itemRef="Item"/>"#, &[("Item", 1)]),
        rooted(&format!("<bpmn:itemDefinition xmlns:ty=\"{TYPES}\" id=\"Item\" structureRef=\"ty:Order\"/>"), &[]),
    ];
    file
}

#[test]
fn the_first_vector_is_written_to_the_byte() {
    let file = first();
    let (text, told) = kept(&file);
    let model = text.split("  <bpmndi:BPMNDiagram").next().unwrap();
    assert_eq!(model, FIRST.replace("SPACES", SPACES));
    assert_eq!(told, Details { written: 11, left_out: Vec::new() });
    // The same is written each time.
    assert_eq!(kept(&file).0, text);
}

#[test]
fn a_file_whose_details_are_taken_out_is_the_one_that_never_had_any() {
    let mut file = first();
    let with_them = kept(&file).0;
    file.settings = Arc::default();
    file.roots = Vec::new();
    file.pages[0].settings = Arc::default();
    let content = &mut file.pages[0].processes[0].content;
    content.nodes.iter_mut().for_each(|step| step.common.settings = Arc::default());
    content.flows[1].common.settings = Arc::default();
    let (without, told) = kept(&file);
    assert_eq!(told, Details::default());
    let mut root = parse(with_them.as_bytes()).unwrap();
    root.attrs.retain(|(name, _)| name != "xmlns:ty" && name != "expressionLanguage");
    root.children.retain(|child| !matches!(child, Child::El(el) if ["import", "itemDefinition", "message"].contains(&el.local())));
    strip(&mut root);
    assert_eq!(whole(&root), whole(&parse(without.as_bytes()).unwrap()));
}

/// Takes the details of the first vector out of `el`, and lets the process be what DiaCraft makes of a page.
fn strip(el: &mut El) {
    for child in &mut el.children {
        let Child::El(child) = child else { continue };
        child.attrs.retain(|(name, _)| !["messageRef", "gatewayDirection", "implementation", "evaluatesToTypeRef"].contains(&name.as_str()));
        if child.is("process") {
            child.set_attr("name", "Page-1");
            child.set_attr("isExecutable", "false");
        }
        child.children.retain(|child| !matches!(child, Child::El(el) if el.is("timeDate")));
        strip(child);
    }
}

/// `el` in words, without the blanks between its elements.
fn whole(el: &El) -> String {
    let children: String = el.elements().map(whole).collect();
    let text = if children.is_empty() { el.text().trim().to_owned() } else { String::new() };
    format!("<{} {:?}>{text}{children}</>", el.name, el.attrs)
}

/// The word for the direction of a gateway into which `incoming` flows come and out of which `outgoing` go, when its entry says `kept`.
fn direction(kept_word: Option<&str>, incoming: u32, outgoing: u32) -> Option<String> {
    let mut way = node(1, "", NodeKind::Gateway(Gateway::Parallel));
    if let Some(word) = kept_word {
        way = with(way, Of::Element, &format!("<details gatewayDirection=\"{word}\"/>"), &[]);
    }
    let into = (0..incoming).map(|at| flow(20 + at, 2, 1));
    let out = (0..outgoing).map(|at| flow(40 + at, 1, 2));
    let file = one_process(Scope { nodes: vec![way, task(2, "")], flows: into.chain(out).collect(), ..Scope::default() });
    let (_, told) = kept(&file);
    assert!(told.left_out.is_empty(), "the drawing says it, so nobody is told");
    by_id(&root(&file), "gateway_1_1").attr("gatewayDirection").map(str::to_owned)
}

#[test]
fn the_direction_of_a_gateway_follows_the_flows() {
    assert_eq!(direction(Some("Converging"), 2, 1).as_deref(), Some("Converging"));
    assert_eq!(direction(Some("Converging"), 2, 2).as_deref(), Some("Mixed"));
    assert_eq!(direction(Some("Converging"), 1, 2).as_deref(), Some("Diverging"));
    assert_eq!(direction(Some("Mixed"), 1, 1), None);
    for (incoming, outgoing) in [(2, 1), (2, 2), (1, 2)] {
        assert_eq!(direction(None, incoming, outgoing), None);
    }
}

#[test]
fn a_type_without_a_prefix_gets_one_that_the_root_declares() {
    let schema = "http://www.w3.org/2001/XMLSchema";
    let mut file = nodes(vec![task(1, "")]);
    file.roots = vec![of_document(&format!("<bpmn:itemDefinition xmlns=\"{schema}\" id=\"Item\" structureRef=\"string\"/>"), &[])];
    let (text, told) = kept(&file);
    assert!(text.contains(&format!(" xmlns:ns1=\"{schema}\" ")), "{text}");
    assert!(text.contains("\n  <bpmn:itemDefinition id=\"Item\" structureRef=\"ns1:string\"/>\n"), "{text}");
    assert_eq!((told.written, told.left_out), (1, Vec::new()));
    // One whose element gives that prefix another meaning is not written with a wrong one.
    let hidden = format!("<bpmn:itemDefinition xmlns=\"{schema}\" xmlns:ns1=\"urn:x\" id=\"Item\" structureRef=\"string\"/>");
    file.roots = vec![of_document(&hidden, &[])];
    let (text, told) = kept(&file);
    assert!(!text.contains("itemDefinition"));
    assert_eq!((told.written, told.left_out), (0, vec![Key::Definitions]));
}

#[test]
fn a_detail_that_counts_on_another_meaning_of_the_writers_prefix_is_left_out() {
    let condition = |declared: &str| {
        let mut file = one_process(Scope { nodes: vec![task(1, ""), task(2, "")], flows: vec![flow(3, 1, 2)], ..Scope::default() });
        let content = &mut file.pages[0].processes[0].content;
        content.flows[0].condition = Some(Expression { text: text("x"), language: text("") });
        content.flows[0].common.settings =
            held(vec![details(Of::Condition, &format!("<details {declared} evaluatesToTypeRef=\"bpmn:Flag\"/>"))], &[]);
        kept(&file)
    };
    let (text, told) = condition("xmlns:bpmn=\"urn:other\"");
    assert!(!text.contains("evaluatesToTypeRef"));
    assert_eq!((told.written, told.left_out), (0, vec![key(3)]));
    assert!(condition("").0.contains(" evaluatesToTypeRef=\"bpmn:Flag\">x</"));
}

#[test]
fn where_two_meanings_of_a_prefix_meet_the_later_element_declares_it_itself() {
    let service = |shape: u32, uri: &str| {
        let part = format!(
            "<details><bpmn:property xmlns:ty=\"{uri}\" id=\"P{shape}\"><bpmn:documentation>ty:x</bpmn:documentation></bpmn:property></details>"
        );
        with(task(shape, ""), Of::Element, &part, &[])
    };
    let (text, told) = kept(&nodes(vec![service(1, "urn:one"), service(2, "urn:two"), service(3, "urn:one")]));
    assert!(told.left_out.is_empty());
    assert_eq!([text.matches("xmlns:ty=\"urn:one\"").count(), text.matches("xmlns:ty=\"urn:two\"").count()], [1, 1]);
    assert!(text.contains("<bpmn:property xmlns:ty=\"urn:two\" id=\"P2\">"), "{text}");
    // So does the element of an attribute.
    let mut file = one_process(Scope { nodes: vec![task(1, ""), task(2, "")], flows: vec![flow(3, 1, 2), flow(4, 2, 1)], ..Scope::default() });
    for (flow, uri) in file.pages[0].processes[0].content.flows.iter_mut().zip(["urn:one", "urn:two"]) {
        flow.condition = Some(Expression { text: super::text("x"), language: super::text("") });
        flow.common.settings = held(vec![details(Of::Condition, &format!("<details xmlns:ty=\"{uri}\" evaluatesToTypeRef=\"ty:Flag\"/>"))], &[]);
    }
    let text = kept(&file).0;
    assert!(text.contains(" xmlns:ty=\"urn:two\" evaluatesToTypeRef=\"ty:Flag\">x</"), "{text}");
}

#[test]
fn what_the_drawing_says_wins_but_for_what_the_file_says_better() {
    let call = make::activity(Work::Task { task: Task::Plain, script: text("") });
    let mut file = nodes(vec![node(1, "Pay", call)]);
    // The name of a step is the text of its shape.
    let own = r#"<details name="Pay" completionQuantity="2"/>"#;
    file.pages[0].processes[0].content.nodes[0].common.settings = held(vec![details(Of::Element, own)], &[]);
    assert_eq!(kept(&file).1, Details { written: 1, left_out: vec![key(1)] });
    // The mark that a process can be run is the file's, and so is the name of the process of a page.
    for (kept_word, written) in [("true", "true"), ("1", "1"), ("false", "false")] {
        file.pages[0].settings = held(vec![details(Of::Process, &format!("<details isExecutable=\"{kept_word}\"/>"))], &[]);
        assert_eq!(all(&root(&file), "bpmn:process")[0].attr("isExecutable"), Some(written));
    }
}

#[test]
fn a_data_object_that_nothing_refers_to_is_a_detail_of_its_process() {
    let mut file = nodes(vec![task(1, "")]);
    file.pages[0].settings = held(vec![details(Of::Process, r#"<details><bpmn:dataObject id="Var" name="limit"/></details>"#)], &[]);
    let (text, told) = kept(&file);
    assert!(text.contains("<bpmn:dataObject id=\"Var\" name=\"limit\"/>"));
    assert_eq!(told, Details { written: 1, left_out: Vec::new() });
}

/// The mark of a pool says that several take part. A pool with no mark keeps what its file said of one or none.
#[test]
fn a_pool_with_no_mark_keeps_the_numbers_that_say_no_more_than_one() {
    let saved = |numbers: &str, is_many: bool| {
        let settings = held(vec![details(Of::Multiplicity, &format!("<details {numbers}/>"))], &[]);
        let pool = Participant { common: Common { settings, ..make::common(key(2), "Shop") }, process: None, is_many };
        let common = make::common(Key::Collaboration(1), "");
        let talk = Collaboration { common, participants: vec![pool], flows: Vec::new(), artifacts: Vec::new(), page_rows: Vec::new() };
        let written = file(vec![page(1, Plane::Collaboration, Some(talk), Vec::new())]);
        let (_, told) = kept(&written);
        let most = all(&root(&written), "bpmn:participantMultiplicity").first().map(|el| el.attrs.clone());
        (most, told.written, told.left_out.len())
    };
    let says = |numbers: &[(&str, &str)]| Some(numbers.iter().map(|(name, number)| ((*name).to_owned(), (*number).to_owned())).collect::<Vec<_>>());
    assert_eq!(saved(r#"minimum="1""#, false), (says(&[("minimum", "1")]), 1, 0));
    assert_eq!(saved(r#"maximum="0""#, false), (says(&[("maximum", "0")]), 1, 0));
    // The most stands where the writer has it, before what else is kept.
    assert_eq!(saved(r#"minimum="2" maximum="5""#, true), (says(&[("maximum", "5"), ("minimum", "2")]), 2, 0));
    // Only the most says that there are several, whatever a file says of the least.
    assert_eq!(saved(r#"minimum="7""#, false), (says(&[("minimum", "7")]), 1, 0));
    assert_eq!(saved(r#"minimum="7" maximum="0""#, false), (says(&[("minimum", "7"), ("maximum", "0")]), 2, 0));
    // The mark was taken off, or put on.
    assert_eq!(saved(r#"minimum="2" maximum="5""#, false), (None, 0, 1));
    assert_eq!(saved(r#"minimum="1" maximum="0""#, true), (says(&[("maximum", "2"), ("minimum", "1")]), 1, 1));
}

#[test]
fn a_timer_has_the_first_of_two_times() {
    let both = "<details><bpmn:timeDate>2027</bpmn:timeDate><bpmn:timeCycle>R3</bpmn:timeCycle></details>";
    let (text, told) = kept(&nodes(vec![told_at(both)]));
    assert!(text.contains("<bpmn:timeDate>2027</bpmn:timeDate>") && !text.contains("timeCycle"));
    assert_eq!(told, Details { written: 1, left_out: vec![key(1)] });
}

fn told_at(date: &str) -> Node {
    told(1, Position::Intermediate, Trigger::Timer, date, &[])
}

#[test]
fn a_loop_keeps_what_no_shape_shows() {
    let mut step = task(1, "");
    if let NodeKind::Activity { repeats, .. } = &mut step.kind {
        *repeats = Repeats::Standard;
    }
    let text = "<details testBefore=\"true\" loopMaximum=\"3\"><bpmn:loopCondition> a &lt; b </bpmn:loopCondition></details>";
    let (text, told) = kept(&nodes(vec![with(step, Of::Loop, text, &[])]));
    assert!(
        text.contains(
            "<bpmn:standardLoopCharacteristics testBefore=\"true\" loopMaximum=\"3\">\n        <bpmn:loopCondition> a &lt; b </bpmn:loopCondition>"
        ),
        "{text}"
    );
    assert_eq!(told, Details { written: 3, left_out: Vec::new() });
}
