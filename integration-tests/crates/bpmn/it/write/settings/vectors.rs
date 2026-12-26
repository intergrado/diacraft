//! The vectors of the specification that ask for a place, for the scope of a prefix and for what is told.

use diacraft_bpmn::write::Ids;

use super::super::make::{common, drawn, event, file, lane_set, node, object, page, process, resource};
use super::super::model::{Collaboration, Lane, Look, Participant, Plane, SubProcess};
use super::*;

/// The file with prefixes that mean another thing on the root, as it is saved, `SPACES` left out.
const SCOPES: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions SPACES xmlns="http://example.com/pay" xmlns:ns1="http://purl.org/dc/elements/1.1/" xmlns:a="urn:example:one" xmlns:t="http://example.com/pay" id="definitions" targetNamespace="http://example.com/pay" exporter="DiaCraft" exporterVersion="0.3.1">
  <bpmn:process id="process_1" name="Page-1" isExecutable="false">
    <bpmn:task id="T" ns1:creator="Ann" a:mode="x">
      <bpmn:extensionElements>
        <a:one ref="t:T"/>
        <a:two xmlns:a="urn:example:two"/>
        <kind xmlns="urn:example:three" xsi:type="a:Kind"/>
        <plain xmlns=""/>
        <a:typed xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xsi:type="tExpression"/>
      </bpmn:extensionElements>
    </bpmn:task>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="diagram_1" name="Page-1" resolution="96">
    <bpmndi:BPMNPlane id="diagram_1_plane" bpmnElement="process_1" diacraft:pageX="0" diacraft:pageY="0" diacraft:pageWidth="816" diacraft:pageHeight="1056">
      <bpmndi:BPMNShape id="T_di" bpmnElement="T">
        <dc:Bounds x="100" y="100" width="80" height="60"/>
      </bpmndi:BPMNShape>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"##;

/// The file with a setting on each thing that no shape of its own shows, as it is saved, `SPACES` left out.
const HOLDERS: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions SPACES xmlns="urn:app.diacraft:bpmn" xmlns:acme="urn:example:acme" id="definitions" targetNamespace="urn:app.diacraft:bpmn" exporter="DiaCraft" exporterVersion="0.3.1">
  <bpmn:resource id="R" name="Clerk" acme:r="1"/>
  <bpmn:collaboration id="C" acme:c="1">
    <bpmn:participant id="P" name="Shop" processRef="Q" acme:p="1">
      <bpmn:participantMultiplicity maximum="2" acme:m="1"/>
    </bpmn:participant>
  </bpmn:collaboration>
  <bpmn:process id="Q" name="Order" isExecutable="false" acme:q="1">
    <bpmn:laneSet id="Q_lanes" acme:s="1">
      <bpmn:lane id="L" name="Sales" acme:l="1"/>
    </bpmn:laneSet>
    <bpmn:dataObject id="slip" acme:o="1"/>
    <bpmn:dataObjectReference id="D1" name="Slip" dataObjectRef="slip" acme:d="1"/>
    <bpmn:dataObjectReference id="D2" name="Slip" dataObjectRef="slip"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="diagram_1" name="Page-1" resolution="96">
    <bpmndi:BPMNPlane id="diagram_1_plane" bpmnElement="C" diacraft:pageX="0" diacraft:pageY="0" diacraft:pageWidth="816" diacraft:pageHeight="1056">
      <bpmndi:BPMNShape id="P_di" bpmnElement="P">
        <dc:Bounds x="100" y="100" width="80" height="60"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="L_di" bpmnElement="L">
        <dc:Bounds x="200" y="100" width="80" height="60"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="D1_di" bpmnElement="D1">
        <dc:Bounds x="300" y="100" width="80" height="60"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="D2_di" bpmnElement="D2">
        <dc:Bounds x="400" y="100" width="80" height="60"/>
      </bpmndi:BPMNShape>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"##;

/// A task with settings of four programs, one of which has the prefix that the writer gives the bounds.
fn scopes() -> File {
    let content = [
        r#"<a:one xmlns:a="urn:example:one" xmlns:t="http://example.com/pay" ref="t:T"/>"#,
        r#"<a:two xmlns:a="urn:example:two"/>"#,
        r#"<kind xmlns="urn:example:three" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:a="urn:example:one" xsi:type="a:Kind"/>"#,
        r#"<plain xmlns=""/>"#,
        r#"<a:typed xmlns:a="urn:example:one" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xsi:type="tExpression"/>"#,
    ];
    let attributes = [("xmlns:dc", "http://purl.org/dc/elements/1.1/"), ("xmlns:a", "urn:example:one"), ("dc:creator", "Ann"), ("a:mode", "x")];
    let mut file = nodes(vec![holding(1, vec![part(Of::Element, &attributes, &content)])]);
    file.namespace = Some(text("http://example.com/pay"));
    file.kept = vec![(key(1), text("T"))];
    file
}

/// A pool with a lane and two references to one data object, and a resource.
fn holders() -> File {
    let one = |of, name| part(of, &[ACME, (name, "1")], &[]);
    let pool = Key::PoolProcess { page: 1, shape: 2 };
    let mut shop = Participant { common: common(key(2), "Shop"), process: Some(pool), is_many: true };
    shop.common.settings =
        held(vec![one(Of::Element, "acme:p"), one(Of::Multiplicity, "acme:m"), one(Of::Process, "acme:q"), one(Of::Lanes, "acme:s")]);
    let mut sales = Lane { common: common(key(3), "Sales"), members: Vec::new() };
    sales.common.settings = held(vec![one(Of::Element, "acme:l")]);
    let slip = |shape, parts| {
        let mut slip = object(shape, "Slip", "slip");
        slip.common.settings = held(parts);
        slip
    };
    let data = vec![slip(4, vec![one(Of::Element, "acme:d"), one(Of::Behind, "acme:o")]), slip(5, vec![one(Of::Behind, "acme:o")])];
    let order = process(pool, "Order", Scope { lanes: vec![lane_set("", vec![sales])], data, ..Scope::default() });
    let collaboration = common(Key::Collaboration(1), "");
    let collaboration =
        Collaboration { common: collaboration, participants: vec![shop], flows: Vec::new(), artifacts: Vec::new(), page_rows: Vec::new() };
    let mut whole = drawn(file(vec![page(1, Plane::Collaboration, Some(collaboration), vec![order])]));
    whole.pages[0].settings = held(vec![one(Of::Collaboration, "acme:c")]);
    whole.resources = vec![resource(Key::Resource(1), "Clerk", false)];
    whole.resources[0].settings = held(vec![one(Of::Element, "acme:r")]);
    let ids = [(Key::Collaboration(1), "C"), (key(2), "P"), (pool, "Q"), (key(3), "L"), (key(4), "D1"), (key(5), "D2"), (Key::Resource(1), "R")];
    whole.kept = ids.map(|(key, id)| (key, text(id))).to_vec();
    whole
}

/// The service task of the first vector as another activity.
fn paying(change: impl FnOnce(&mut NodeKind)) -> File {
    let mut step = pay(1);
    change(&mut step.kind);
    let mut file = nodes(vec![step]);
    file.kept = vec![(key(1), text("T"))];
    file
}

fn repeating(repeats: Repeats) -> File {
    paying(|kind| {
        if let NodeKind::Activity { repeats: how, .. } = kind {
            *how = repeats;
        }
    })
}

fn working(work: Work) -> File {
    paying(|kind| {
        if let NodeKind::Activity { work: what, .. } = kind {
            *what = work;
        }
    })
}

fn sub_process() -> Work {
    Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content: Scope::default(), page_rows: Vec::new() }
}

/// The names of what stands in the extension of `el`.
fn extension(el: &El) -> Vec<&str> {
    el.elements().filter(|child| child.name == "bpmn:extensionElements").flat_map(El::elements).map(|child| child.name.as_str()).collect()
}

#[test]
fn a_prefix_that_means_another_thing_on_the_root_is_declared_by_the_element_and_replaced_on_an_attribute() {
    let (file, told) = kept(&scopes());
    assert_eq!(file, SCOPES.replace("SPACES", SPACES));
    let spaces = ["http://purl.org/dc/elements/1.1/", "urn:example:one", "urn:example:two", "urn:example:three", ""];
    assert_eq!(namespaces(&told), spaces);
    assert!(is_all_there(&told));
}

#[test]
fn what_no_shape_of_its_own_shows_gets_its_settings_back() {
    let (file, told) = kept(&holders());
    assert_eq!(file, HOLDERS.replace("SPACES", SPACES));
    assert!(is_all_there(&told));
}

#[test]
fn of_two_holders_of_one_element_the_first_gives_its_settings_and_the_other_is_told_of_when_it_says_something_else() {
    let mut file = holders();
    let behind = |attributes: &[(&str, &str)]| held(vec![part(Of::Behind, attributes, &[])]);
    let data = |file: &mut File, at: usize, settings| file.pages[0].processes[0].content.data[at].common.settings = settings;
    data(&mut file, 1, behind(&[ACME, ("acme:o", "2")]));
    let (text, told) = kept(&file);
    assert!(text.contains(r#"<bpmn:dataObject id="slip" acme:o="1"/>"#));
    assert_eq!(told.left_out, [key(5)]);
    // Another prefix and another order say the same.
    data(&mut file, 0, behind(&[ACME, BETA, ("acme:o", "1"), ("beta:o", "2")]));
    data(&mut file, 1, behind(&[("xmlns:b", "urn:example:beta"), ("xmlns:a", "urn:example:acme"), ("b:o", "2"), ("a:o", "1")]));
    let (text, told) = kept(&file);
    assert!(text.contains(r#"<bpmn:dataObject id="slip" acme:o="1" beta:o="2"/>"#) && is_all_there(&told));
    // The first that has any gives them.
    data(&mut file, 0, Arc::default());
    let (text, told) = kept(&file);
    assert!(text.contains(r#"<bpmn:dataObject id="slip" b:o="2" a:o="1"/>"#) && is_all_there(&told), "{text}");
}

#[test]
fn settings_stay_with_a_task_that_is_made_another_activity() {
    for (file, name) in [
        (working(Work::Task { task: Task::User, script: text("") }), "bpmn:userTask"),
        (working(sub_process()), "bpmn:subProcess"),
        (repeating(Repeats::Standard), "bpmn:serviceTask"),
    ] {
        let told = kept(&file).1;
        assert!(is_all_there(&told), "{name}: {told:?}");
        let root = root(&file);
        let step = by_id(&root, "T");
        assert_eq!((step.name.as_str(), step.attr("acme:topic")), (name, Some("pay")));
        assert_eq!(extension(step), ["acme:inputs", "beta:note", "acme:retry"]);
        let repeats = step.elements().find(|child| child.name.ends_with("LoopCharacteristics")).unwrap();
        assert_eq!(repeats.attr("acme:collection"), Some("orders"));
        assert_plain_beside_them(&file);
    }
    // One that does not repeat has no place for what stood on its loop.
    let file = repeating(Repeats::No);
    let (text, told) = kept(&file);
    assert_eq!(told.left_out, [key(1)]);
    assert!(!text.contains("acme:collection") && text.contains("acme:topic=\"pay\"") && text.contains("<acme:retry times=\"3\"/>"));
}

#[test]
fn a_definition_of_an_event_gets_its_settings_back_when_it_is_of_the_same_kind() {
    let with = |triggers: &[Trigger]| {
        let mut catch = node(1, "", event(Position::Intermediate, triggers));
        catch.common.settings = held(vec![
            part(Of::Definition { n: 1, kind: Trigger::Message }, &[ACME, ("acme:channel", "in")], &[]),
            part(Of::Definition { n: 2, kind: Trigger::Timer }, &[ACME, ("acme:zone", "UTC")], &[]),
        ]);
        let file = nodes(vec![catch]);
        let told = kept(&file).1;
        let root = root(&file);
        let said = |name: &str, attribute: &str| all(&root, name).first().and_then(|el| el.attr(attribute)).map(str::to_owned);
        let (channel, zone) = (said("bpmn:messageEventDefinition", "acme:channel"), said("bpmn:timerEventDefinition", "acme:zone"));
        (channel.is_some(), zone.is_some(), told.left_out.len(), told.namespaces.len())
    };
    assert_eq!(with(&[Trigger::Message, Trigger::Timer]), (true, true, 0, 1));
    assert_eq!(with(&[Trigger::Timer]), (false, false, 1, 0));
    assert_eq!(with(&[Trigger::Message]), (true, false, 1, 1));
    assert_eq!(with(&[Trigger::Timer, Trigger::Message]), (false, false, 1, 0));
}

#[test]
fn every_text_of_a_setting_comes_back_as_it_was() {
    let content = [
        "<!--first-->",
        "<acme:t xmlns:acme=\"urn:example:acme\" a=\"1&#10;2&#9;3\">x&#13;y]]&gt;<?go now?><!--c--><![CDATA[<b>]]> </acme:t>",
        "<!--last-->",
    ];
    let file = nodes(vec![holding(1, vec![part(Of::Element, &[], &content)])]);
    let (text, told) = kept(&file);
    let lines = "
        <!--first-->
        <acme:t a=\"1&#10;2&#9;3\">x&#13;y]]&gt;<?go now?><!--c-->&lt;b&gt; </acme:t>
        <!--last-->
";
    assert!(text.contains(lines) && is_all_there(&told), "{text}");
    let el = all(&root(&file), "acme:t")[0].clone();
    assert_eq!(el.attr("a"), Some("1\n2\t3"));
    assert_eq!(el.text(), "x\ry]]><b> ");

    // Comments without an element beside them are nothing, and nothing is said of them.
    let file = nodes(vec![holding(1, vec![part(Of::Element, &[], &["<!--first-->"])])]);
    let (text, told) = kept(&file);
    assert_eq!((text, told), kept(&plain(&file)));
}

#[test]
fn a_copy_whose_settings_name_the_original_is_told_of() {
    let naming = |shape, setting: &str| {
        let setting = format!(r#"<acme:{setting} xmlns:acme="urn:example:acme" task="T"/>"#);
        holding(shape, vec![part(Of::Element, &[], &[&setting])])
    };
    let mut file = nodes(vec![naming(1, "self"), naming(2, "after")]);
    file.kept = vec![(key(1), text("T")), (key(2), text("U"))];
    let (_, told) = kept(&file);
    assert!(is_all_there(&told));

    let copy = |shapes: &[(u32, &str, &str)]| {
        let mut steps = vec![naming(1, "self"), naming(2, "after")];
        steps.extend(shapes.iter().map(|(shape, setting, _)| naming(*shape, setting)));
        let mut file = nodes(steps);
        file.kept = vec![(key(1), text("T")), (key(2), text("U"))];
        file.kept.extend(shapes.iter().map(|(shape, _, id)| (key(*shape), text(id))));
        let (text, told) = kept(&file);
        // Every setting is as it was.
        assert_eq!(text.matches("<acme:self task=\"T\"/>").count() + text.matches("<acme:after task=\"T\"/>").count(), 2 + shapes.len());
        assert!(told.left_out.is_empty());
        assert_eq!(Ids::of(&file).replaced(), told.given_up);
        told.given_up
    };
    assert_eq!(copy(&[(3, "self", "T")]), [key(3)]);
    // The copy of the other task names the task that was copied with it, and gave its own id up too.
    assert_eq!(copy(&[(3, "self", "T"), (4, "after", "U")]), [key(3), key(4)]);
}

#[test]
fn an_id_that_a_setting_holds_is_given_to_no_new_shape() {
    let held = part(Of::Element, &[], &[r#"<acme:x xmlns:acme="urn:example:acme" id="activity_1_9"/>"#]);
    let file = nodes(vec![holding(1, vec![held]), task(9, "")]);
    let (text, told) = kept(&file);
    assert!(text.contains(r#"<acme:x id="activity_1_9"/>"#) && text.contains(r#"<bpmn:task id="activity_1_9_1"/>"#), "{text}");
    assert!(is_all_there(&told));
}

#[test]
fn a_color_that_the_drawing_gives_wins_over_a_kept_one() {
    let colors =
        [("xmlns:color", "http://www.omg.org/spec/BPMN/non-normative/color/1.0"), BETA, ("color:border-color", "red"), ("beta:fill", "#ffcc00")];
    let mut file = nodes(vec![holding(1, vec![part(Of::Shape, &colors, &[])])]);
    let look = Look { fill: Some([255, 204, 0]), ..Look::default() };
    file.pages[0].diagram.shapes[0].look = look;
    let (text, told) = kept(&file);
    assert!(text.contains(r##" color:background-color="#ffcc00" color:border-color="red" beta:fill="#ffcc00">"##), "{text}");
    assert!(is_all_there(&told));
    assert_eq!(text.matches("xmlns:color=").count(), 1);

    file.pages[0].diagram.shapes[0].look = Look { line: Some([0, 51, 102]), ..look };
    let (text, told) = kept(&file);
    assert!(text.contains(r##" color:background-color="#ffcc00" color:border-color="#003366" beta:fill="#ffcc00">"##), "{text}");
    assert!(is_all_there(&told));
}

#[test]
fn the_file_of_each_vector_is_the_one_without_settings_once_their_names_are_taken_out() {
    for file in [first(), scopes(), holders(), repeating(Repeats::No), working(sub_process())] {
        assert_plain_beside_them(&file);
    }
}
