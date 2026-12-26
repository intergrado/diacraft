//! What a file names it holds, of a kind that may stand there, each once: a file that does not is not written.

use diacraft_bpmn::write::{Refusal, model};

use super::make::{activity, common, data_flow, drawn, event, file, flow, key, lane_set, node, object, page, process, resource, task, text};
use super::model::{
    Artifact, Called, Collaboration, Direction, Gateway, Key, Lane, MessageFlow, NodeKind, Participant, Plane, Position, Role, RoleKind, Scope,
    SubProcess, Trigger, Work,
};
use super::try_written;

const POOL: Key = Key::PoolProcess { page: 1, shape: 1 };
/// A key that no element of any file has.
const NOTHING: u32 = 999;

/// One file in which every field that names an element names one: two pools, a flow of each kind, lanes, a boundary event, a default flow, a call, a role, data and a shape for each element.
fn base() -> model::File {
    let participant = |shape, name, of| Participant { common: common(key(shape), name), process: of, is_many: false };
    let collaboration = Collaboration {
        common: common(Key::Collaboration(1), ""),
        participants: vec![participant(1, "P", Some(POOL)), participant(2, "Q", None)],
        flows: vec![MessageFlow { common: common(key(40), ""), source: key(20), target: key(2), message: Some(key(90)) }],
        artifacts: vec![
            Artifact::Association { common: common(key(50), ""), source: key(51), target: key(20), direction: Direction::None },
            Artifact::Annotation { common: common(key(51), ""), text: text("note") },
        ],
        page_rows: Vec::new(),
    };
    let mut pay = task(20, "Pay");
    pay.roles = vec![Role { kind: RoleKind::Responsible, resource: Key::Resource(1) }];
    pay.inputs = vec![data_flow(60, 70, false)];
    pay.outputs = vec![data_flow(61, 70, false)];
    let mut late = node(21, "Late", event(Position::Intermediate, &[Trigger::Timer]));
    if let NodeKind::Event { attached_to, .. } = &mut late.kind {
        *attached_to = Some(key(20));
    }
    let mut way = node(22, "", NodeKind::Gateway(Gateway::Exclusive));
    way.default = Some(key(43));
    let content = Scope {
        lanes: vec![lane_set("", vec![Lane { common: common(key(3), "L"), members: vec![key(20), key(10)] }])],
        nodes: vec![
            node(10, "", event(Position::Start, &[])),
            pay,
            late,
            way,
            node(23, "", activity(Work::Call(Called::Process(Key::PageProcess(1))))),
            node(11, "", event(Position::End, &[])),
        ],
        data: vec![object(70, "D", "")],
        flows: vec![flow(41, 10, 20), flow(42, 20, 22), flow(43, 22, 11)],
        artifacts: Vec::new(),
    };
    let alone = process(Key::PageProcess(1), "Page-1", Scope { nodes: vec![task(80, "")], ..Scope::default() });
    let mut whole = file(vec![page(1, Plane::Collaboration, Some(collaboration), vec![alone, process(POOL, "", content)])]);
    whole.resources = vec![resource(Key::Resource(1), "Clerk", false)];
    whole.messages = vec![common(key(90), "M")];
    let mut whole = drawn(whole);
    let line = &mut whole.pages[0].diagram.edges[0];
    (line.from, line.to) = (Some(key(10)), Some(key(20)));
    whole
}

fn refused(file: &model::File) -> String {
    match try_written(file) {
        Err(Refusal::Fault(words)) => words,
        other => panic!("{other:?}"),
    }
}

/// The node of the base that stands at `shape`, in the pool's process.
fn node_at(file: &mut model::File, shape: u32) -> &mut model::Node {
    let nodes = &mut file.pages[0].processes[1].content.nodes;
    nodes.iter_mut().find(|node| node.common.key == key(shape)).unwrap()
}

#[test]
fn the_file_in_which_every_field_names_something_is_written() {
    assert!(try_written(&base()).is_ok(), "{:?}", try_written(&base()).map(drop));
}

/// Sets the field to `of` in a fresh base, and expects the refusal that names `field`.
fn expect_refused(field: &str, of: Key, set: &dyn Fn(&mut model::File, Key)) {
    let mut file = base();
    set(&mut file, of);
    assert_eq!(refused(&file), format!("{field} names nothing"), "{of:?}");
}

/// The field names something of a wrong kind, and then nothing.
fn expect_both(field: &str, wrong: Key, set: &dyn Fn(&mut model::File, Key)) {
    expect_refused(field, wrong, set);
    expect_refused(field, key(NOTHING), set);
}

fn pool_flow(file: &mut model::File) -> &mut model::Sequence {
    &mut file.pages[0].processes[1].content.flows[0]
}

fn message(file: &mut model::File) -> &mut MessageFlow {
    &mut file.pages[0].collaboration.as_mut().unwrap().flows[0]
}

fn association(file: &mut model::File, at_source: bool, of: Key) {
    let Some(Artifact::Association { source, target, .. }) = file.pages[0].collaboration.as_mut().unwrap().artifacts.first_mut() else { panic!() };
    *if at_source { source } else { target } = of;
}

#[test]
fn a_flow_of_the_model_names_elements_that_may_stand_at_its_ends() {
    expect_both("sourceRef", key(70), &|file, of| pool_flow(file).source = of);
    expect_both("targetRef", key(1), &|file, of| pool_flow(file).target = of);
    expect_both("sourceRef", key(70), &|file, of| message(file).source = of);
    expect_both("targetRef", key(3), &|file, of| message(file).target = of);
    expect_both("messageRef", key(51), &|file, of| message(file).message = Some(of));
    expect_both("sourceRef", Key::Resource(1), &|file, of| association(file, true, of));
    expect_both("targetRef", Key::PageProcess(1), &|file, of| association(file, false, of));
}

#[test]
fn what_an_element_names_is_of_a_kind_that_may_stand_there() {
    expect_both("attachedToRef", key(22), &|file, of| {
        let NodeKind::Event { attached_to, .. } = &mut node_at(file, 21).kind else { panic!() };
        *attached_to = Some(of);
    });
    expect_both("default", key(20), &|file, of| node_at(file, 22).default = Some(of));
    expect_both("flowNodeRef", key(70), &|file, of| file.pages[0].processes[1].content.lanes[0].lanes[0].members[0] = of);
    expect_both("calledElement", key(80), &|file, of| node_at(file, 23).kind = activity(Work::Call(Called::Process(of))));
    expect_both("resourceRef", key(80), &|file, of| node_at(file, 20).roles[0].resource = of);
    expect_both("processRef", key(80), &|file, of| file.pages[0].collaboration.as_mut().unwrap().participants[0].process = Some(of));
    expect_both("sourceRef", key(80), &|file, of| node_at(file, 20).inputs[0].data = of);
    expect_both("targetRef", key(90), &|file, of| node_at(file, 20).outputs[0].data = of);
}

#[test]
fn what_the_diagram_names_is_of_a_kind_that_may_be_drawn() {
    // The page of an activity names a sub-process.
    expect_both("bpmnElement", key(20), &|file, of| file.pages[0].plane = Plane::Activity(of));
    expect_both("bpmnElement", Key::PageProcess(1), &|file, of| file.pages[0].diagram.shapes[0].of = of);
    expect_both("bpmnElement", key(20), &|file, of| file.pages[0].diagram.edges[0].key = of);
    expect_both("sourceElement", Key::Resource(1), &|file, of| file.pages[0].diagram.edges[0].from = Some(of));
    expect_both("targetElement", Key::PageProcess(1), &|file, of| file.pages[0].diagram.edges[0].to = Some(of));
    // An edge that stands for data joined to a flow is made from the key of the two halves alone.
    expect_both("bpmnElement", key(41), &|file, of| {
        let line = &mut file.pages[0].diagram.edges[0];
        (line.key, line.names_element, line.from, line.to) = (of, false, None, None);
    });
}

#[test]
fn a_plane_without_what_it_names_is_not_written() {
    let mut without_collaboration = base();
    without_collaboration.pages[0].collaboration = None;
    without_collaboration.pages[0].diagram.edges.clear();
    without_collaboration.pages[0].diagram.shapes.clear();
    assert_eq!(refused(&without_collaboration), "bpmnElement names nothing");
    let without_process = file(vec![page(1, Plane::Process, None, Vec::new())]);
    assert_eq!(refused(&without_process), "bpmnElement names nothing");
}

#[test]
fn an_event_that_is_no_boundary_event_names_no_activity_in_the_file() {
    let mut start = base();
    let NodeKind::Event { attached_to, .. } = &mut node_at(&mut start, 10).kind else { panic!() };
    *attached_to = Some(key(NOTHING));
    assert!(try_written(&start).is_ok());
}

#[test]
fn an_edge_has_two_points() {
    for points in [Vec::new(), vec![(1.0, 1.0)]] {
        let mut short = base();
        short.pages[0].diagram.edges[0].points = points;
        assert_eq!(refused(&short), "an edge has fewer than two points");
    }
}

#[test]
fn a_flow_node_stands_in_one_lane() {
    let mut twice = base();
    let lanes = &mut twice.pages[0].processes[1].content.lanes[0].lanes;
    lanes.push(Lane { common: common(key(4), "M"), members: vec![key(20)] });
    assert_eq!(refused(&twice), "a flow node stands in two lanes");
    let mut again = base();
    again.pages[0].processes[1].content.lanes[0].lanes[0].members = vec![key(20), key(20)];
    assert_eq!(refused(&again), "a flow node stands in two lanes");
}

#[test]
fn an_association_ends_at_no_line_of_data_joined_to_a_flow() {
    let mut whole = base();
    let pay = node_at(&mut whole, 20);
    pay.inputs.push(data_flow(64, 70, true));
    pay.outputs.push(data_flow(64, 70, true));
    assert!(try_written(&whole).is_ok(), "{:?}", try_written(&whole).map(drop));
    for (at_source, field) in [(true, "sourceRef"), (false, "targetRef")] {
        let mut joined = whole.clone();
        association(&mut joined, at_source, key(64));
        assert_eq!(refused(&joined), format!("{field} names nothing"));
    }
}

#[test]
fn an_activity_names_a_resource_once_in_a_role() {
    let mut file = base();
    let pay = node_at(&mut file, 20);
    pay.roles.push(Role { kind: RoleKind::Informed, resource: Key::Resource(1) });
    assert!(try_written(&file).is_ok(), "{:?}", try_written(&file).map(drop));
    let again = node_at(&mut file, 20).roles[0];
    node_at(&mut file, 20).roles.push(again);
    assert_eq!(refused(&file), "an activity names a resource twice in one role");
}

#[test]
fn a_lane_that_names_itself_as_a_member_is_refused() {
    let mut own = base();
    own.pages[0].processes[1].content.lanes[0].lanes[0].members = vec![key(3)];
    assert_eq!(refused(&own), "flowNodeRef names nothing");
}

#[test]
fn two_elements_at_one_key_would_have_one_id_and_are_refused() {
    let mut twice = base();
    twice.pages[0].processes[1].content.nodes.push(task(20, ""));
    assert_eq!(refused(&twice), "the id activity_1_20 stands twice");
    // In two scopes of one process.
    let mut deeper = base();
    let inside = Scope { nodes: vec![task(20, "")], ..Scope::default() };
    let sub = activity(Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content: inside, page_rows: Vec::new() });
    deeper.pages[0].processes[1].content.nodes.push(node(30, "", sub));
    assert_eq!(refused(&deeper), "the id activity_1_20 stands twice");
}

#[test]
fn an_element_is_drawn_once() {
    let mut twice = base();
    let again = twice.pages[0].diagram.shapes[0].clone();
    twice.pages[0].diagram.shapes.push(again);
    assert!(refused(&twice).ends_with("stands twice"));
    let mut pages = base();
    pages.pages.push(page(1, Plane::Collaboration, None, Vec::new()));
    assert_eq!(refused(&pages), "the id diagram_1 stands twice");
}
