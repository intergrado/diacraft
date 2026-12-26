//! Every kind of element is read back as the kind that went in.

use std::sync::Arc;

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Besides, Condition, DataRole, End, Form, Kind, LinkKind};
use diacraft_bpmn::notes::class;

use super::everything::everything;
use super::make::{
    activity, common, data, data_flow, drawn, edge, event, file, flow, key, lane_set, node, nodes, one_process, page, process, task, text,
};
use super::model::{
    Artifact, Called, Collaboration, DataKind, Direction, Expression, File, Gateway, Key, Lane, MessageFlow, Node, NodeKind, Participant, Plane,
    Position, Repeats, Scope, SubProcess, Task, Trigger, Work,
};
use super::{all, by_id, root, texts_of, try_written, written};

const TASKS: [Task; 9] =
    [Task::Plain, Task::Service, Task::Send, Task::Receive, Task::InstantiatingReceive, Task::User, Task::Manual, Task::Script, Task::BusinessRule];

const TRIGGERS: [Trigger; 10] = [
    Trigger::Message,
    Trigger::Timer,
    Trigger::Error,
    Trigger::Escalation,
    Trigger::Cancel,
    Trigger::Compensation,
    Trigger::Conditional,
    Trigger::Link,
    Trigger::Signal,
    Trigger::Terminate,
];

/// `file` written and read. The reader counts nothing but the units.
fn read_back(file: &File) -> Drawing {
    let (drawing, details) = read_with_details(file);
    assert_eq!(details, 0, "{}", written(file));
    drawing
}

/// `file` written and read, and how many technical details the reader finds in it. It counts nothing else but the units.
fn read_with_details(file: &File) -> (Drawing, u64) {
    let drawing = diacraft_bpmn::read(&try_written(file).unwrap().bytes, 1 << 28).unwrap();
    let told: Vec<&str> = drawing.notes.iter().map(|(class, _)| class).collect();
    assert!(told.iter().all(|told| [class::UNITS_USED, class::DETAILS_KEPT].contains(told)), "{told:?}\n{}", written(file));
    let details = drawing.notes.get(class::DETAILS_KEPT).map_or(0, |noted| noted.count);
    (drawing, details)
}

/// The kinds of the shapes of the first page, by the numbers in their ids.
fn kinds(drawing: &Drawing) -> Vec<(u32, Kind)> {
    let number = |id: &str| id.rsplit('_').next().unwrap().parse().unwrap();
    let mut kinds: Vec<(u32, Kind)> = drawing.pages[0].nodes.iter().map(|node| (number(&node.label.id), node.kind.clone())).collect();
    kinds.sort_by_key(|(number, _)| *number);
    kinds
}

fn numbered(kinds: Vec<Kind>) -> Vec<(u32, Kind)> {
    (1..).zip(kinds).collect()
}

fn active(form: Form) -> Kind {
    Kind::Activity { form, repeats: Repeats::No, is_compensation: false }
}

fn numbered_nodes(kinds: Vec<NodeKind>) -> Vec<Node> {
    (1..).zip(kinds).map(|(shape, kind)| node(shape, "Go", kind)).collect()
}

#[test]
fn every_task_is_read_back() {
    let script = |task| if task == Task::Script { "x = 1\ny = 2" } else { "" };
    let steps = TASKS.map(|task| activity(Work::Task { task, script: text(script(task)) }));
    let expected = TASKS.map(|task| active(Form::Task { task, script: text(script(task)) }));
    assert_eq!(kinds(&read_back(&nodes(numbered_nodes(steps.to_vec())))), numbered(expected.to_vec()));

    // A script that a task of another type still has in its data is no part of the file.
    let mut file = nodes(vec![node(1, "", activity(Work::Task { task: Task::User, script: text("x = 1") }))]);
    assert!(!written(&file).contains("x = 1"));
    file.pages[0].processes[0].content.nodes = vec![node(1, "", activity(Work::Task { task: Task::Script, script: text("") }))];
    assert!(!written(&file).contains("bpmn:script>"));
}

#[test]
fn every_sub_process_and_every_call_is_read_back() {
    let sub = |sort, is_triggered| activity(Work::SubProcess { sort, is_triggered, content: Scope::default(), page_rows: Vec::new() });
    let call = |called| activity(Work::Call(called));
    let steps = vec![
        sub(SubProcess::Plain, false),
        sub(SubProcess::Plain, true),
        sub(SubProcess::Transaction, false),
        sub(SubProcess::AdHoc { in_sequence: false }, false),
        sub(SubProcess::AdHoc { in_sequence: true }, false),
        call(Called::Nothing),
        call(Called::Process(Key::PageProcess(1))),
        call(Called::GlobalTask(Task::User)),
        call(Called::GlobalTask(Task::Manual)),
        call(Called::GlobalTask(Task::Script)),
        call(Called::GlobalTask(Task::BusinessRule)),
        call(Called::GlobalTask(Task::Service)),
    ];
    let expected = vec![
        Form::SubProcess,
        Form::EventSubProcess,
        Form::Transaction,
        Form::AdHoc { in_sequence: false, besides: Besides::Nothing },
        Form::AdHoc { in_sequence: true, besides: Besides::Nothing },
        Form::CallOfTask(Task::Plain),
        Form::CallOfProcess,
        Form::CallOfTask(Task::User),
        Form::CallOfTask(Task::Manual),
        Form::CallOfTask(Task::Script),
        Form::CallOfTask(Task::BusinessRule),
        Form::CallOfTask(Task::Plain),
    ];
    let file = nodes(numbered_nodes(steps));
    // No row says that an activity calls the process it stands in, nor that it calls a plain global task: what each calls is a detail, and the id of that task too.
    let (drawing, details) = read_with_details(&file);
    assert_eq!((kinds(&drawing), details), (numbered(expected.into_iter().map(active).collect()), 3));

    // Each global task has the name of the activity that calls it, and an id of its own.
    let root = root(&file);
    let global: Vec<_> =
        root.elements().filter(|el| el.local().starts_with("global")).map(|el| (el.local(), el.attr("id"), el.attr("name"))).collect();
    let expected = [
        ("globalUserTask", Some("activity_1_8_called"), Some("Go")),
        ("globalManualTask", Some("activity_1_9_called"), Some("Go")),
        ("globalScriptTask", Some("activity_1_10_called"), Some("Go")),
        ("globalBusinessRuleTask", Some("activity_1_11_called"), Some("Go")),
        ("globalTask", Some("activity_1_12_called"), Some("Go")),
    ];
    assert_eq!(global, expected);
    assert_eq!(by_id(&root, "activity_1_8").attr("calledElement"), Some("activity_1_8_called"));
}

#[test]
fn an_activity_is_read_back_with_the_way_it_repeats_and_as_compensation() {
    let all = [Repeats::No, Repeats::Standard, Repeats::Parallel, Repeats::Sequential];
    let of = |repeats, is_compensation| NodeKind::Activity { work: Work::Call(Called::Nothing), repeats, is_compensation };
    let steps = all.into_iter().flat_map(|repeats| [of(repeats, false), of(repeats, true)]).collect();
    let read = |repeats, is_compensation| Kind::Activity { form: Form::CallOfTask(Task::Plain), repeats, is_compensation };
    let expected = all.into_iter().flat_map(|repeats| [read(repeats, false), read(repeats, true)]).collect();
    assert_eq!(kinds(&read_back(&nodes(numbered_nodes(steps)))), numbered(expected));
}

/// Where an event of a page is read back as standing: an intermediate one says that it throws only with a trigger, and that it does not interrupt only when it is attached.
fn stands(position: Position, trigger: Trigger, is_attached: bool) -> Position {
    match position {
        Position::IntermediateThrowing if trigger == Trigger::None => Position::Intermediate,
        Position::IntermediateNonInterrupting if !is_attached => Position::Intermediate,
        position => position,
    }
}

#[test]
fn every_trigger_at_every_position_is_read_back() {
    let positions = [
        Position::Start,
        Position::StartNonInterrupting,
        Position::Intermediate,
        Position::IntermediateNonInterrupting,
        Position::IntermediateThrowing,
        Position::End,
    ];
    let mut steps = vec![task(1, "Host")];
    let mut expected = vec![active(Form::Task { task: Task::Plain, script: text("") })];
    let mut add = |position, triggers: &[Trigger], is_parallel, attached_to: Option<Key>, trigger| {
        let shape = u32::try_from(steps.len()).unwrap() + 1;
        steps.push(node(shape, "Go", NodeKind::Event { position, triggers: triggers.to_vec(), is_parallel, attached_to }));
        expected.push(Kind::Event { position: stands(position, trigger, attached_to.is_some()), trigger });
    };
    let several = [Trigger::Message, Trigger::Multiple, Trigger::Signal];
    for position in positions {
        for trigger in TRIGGERS.into_iter().chain([Trigger::None]) {
            add(position, &[trigger], false, None, trigger);
        }
        add(position, &several, false, None, Trigger::Multiple);
        // An event that throws cannot say that all of its triggers count.
        let catches = !matches!(position, Position::IntermediateThrowing | Position::End);
        add(position, &several, true, None, if catches { Trigger::ParallelMultiple } else { Trigger::Multiple });
    }
    for position in [Position::Intermediate, Position::IntermediateNonInterrupting] {
        for trigger in TRIGGERS.into_iter().chain([Trigger::None]) {
            add(position, &[trigger], false, Some(key(1)), trigger);
        }
    }
    let file = nodes(steps);
    let drawing = read_back(&file);
    assert_eq!(kinds(&drawing), numbered(expected));
    // The file says what each boundary event is attached to, and the reader keeps it.
    let root = root(&file);
    let hosts: Vec<_> = all(&root, "bpmn:boundaryEvent").iter().map(|el| el.attr("attachedToRef")).collect();
    assert_eq!(hosts, [Some("activity_1_1"); 22]);
    assert_eq!(drawing.pages[0].nodes.iter().filter(|node| node.attached.is_some()).count(), 22);
}

#[test]
fn a_link_has_the_name_of_its_event_and_a_condition_is_there_though_it_is_empty() {
    let link = |shape, name| node(shape, name, event(Position::IntermediateThrowing, &[Trigger::Link]));
    let root = root(&nodes(vec![link(1, "A"), link(2, ""), node(3, "", event(Position::Start, &[Trigger::Conditional, Trigger::Timer]))]));
    let links: Vec<_> = all(&root, "bpmn:linkEventDefinition").iter().map(|link| (link.attr("id"), link.attr("name"))).collect();
    assert_eq!(links, [(Some("event_1_1_definition"), Some("A")), (Some("event_1_2_definition"), Some(""))]);
    let condition = by_id(&root, "event_1_3_definition").child("condition").unwrap();
    assert_eq!((condition.attr("xsi:type"), condition.children.len()), (Some("bpmn:tFormalExpression"), 0));
    assert_eq!(by_id(&root, "event_1_3_definition_2").name, "bpmn:timerEventDefinition");
}

#[test]
fn every_gateway_is_read_back() {
    let gateways = [
        Gateway::Exclusive,
        Gateway::Inclusive,
        Gateway::Parallel,
        Gateway::Complex,
        Gateway::EventBased,
        Gateway::ExclusiveEventStart,
        Gateway::ParallelEventStart,
    ];
    let drawing = read_back(&nodes(numbered_nodes(gateways.map(NodeKind::Gateway).to_vec())));
    assert_eq!(kinds(&drawing), numbered(gateways.map(Kind::Gateway).to_vec()));
}

#[test]
fn data_messages_and_artifacts_are_read_back() {
    let state = || text("paid");
    let content = Scope {
        data: vec![
            data(1, "Order", DataKind::Object { is_collection: true, state: state(), shared: None }),
            data(2, "", DataKind::Object { is_collection: false, state: text(""), shared: None }),
            data(3, "CRM", DataKind::Store { shared: None }),
            data(4, "Wish", DataKind::Input { is_collection: true, state: state() }),
            data(5, "Parcel", DataKind::Output { is_collection: false, state: text("") }),
        ],
        artifacts: vec![
            Artifact::Annotation { common: common(key(6), ""), text: text("Mind this\nand that") },
            Artifact::Group { common: common(key(7), ""), value: text("Review.Q1") },
            Artifact::Group { common: common(key(8), ""), value: text("") },
        ],
        ..Scope::default()
    };
    let mut file = one_process(content);
    file.messages = vec![common(key(9), "Invoice")];
    let file = drawn(file);
    let drawing = read_back(&file);
    let kind = |is_collection, state: &str, role| Kind::Data { is_collection, state: text(state), role };
    let expected = vec![
        kind(true, "paid", DataRole::Plain),
        kind(false, "", DataRole::Plain),
        Kind::Store,
        kind(true, "paid", DataRole::Input),
        kind(false, "", DataRole::Output),
        Kind::Annotation,
        Kind::Group,
        Kind::Group,
        Kind::Message,
    ];
    assert_eq!(kinds(&drawing), numbered(expected));
    let mut texts: Vec<(Arc<str>, Arc<str>)> = drawing.pages[0].nodes.iter().map(|node| (node.label.id.clone(), node.label.text.clone())).collect();
    texts.sort();
    let texts: Vec<&str> = texts.iter().map(|(_, text)| text.as_ref()).collect();
    // By id: the artifacts, the data, the message.
    assert_eq!(texts, ["Mind this\nand that", "Review.Q1", "", "Order\n[paid]", "", "CRM", "Wish\n[paid]", "Parcel", "Invoice"]);
}

#[test]
fn flows_are_read_back_with_their_kinds_and_ends() {
    let mut steps = vec![task(1, "T"), task(2, "U"), node(3, "", NodeKind::Gateway(Gateway::Inclusive))];
    steps[0].default = Some(key(12));
    steps[2].default = Some(key(13));
    steps[0].inputs = vec![data_flow(14, 4, false)];
    steps[1].outputs = vec![data_flow(15, 4, false)];
    let mut flows = vec![flow(11, 1, 2), flow(12, 1, 3), flow(13, 3, 2), flow(16, 2, 2)];
    flows[0].condition = Some(Expression::default());
    let association = |shape, source, target, direction| Artifact::Association { common: common(key(shape), ""), source, target, direction };
    let content = Scope {
        nodes: steps,
        data: vec![make_object(4)],
        flows,
        artifacts: vec![
            Artifact::Annotation { common: common(key(5), ""), text: text("note") },
            association(17, key(5), key(1), Direction::None),
            association(18, key(5), key(2), Direction::One),
            association(19, key(4), key(5), Direction::Both),
        ],
        ..Scope::default()
    };
    let drawing = read_back(&one_process(content));
    let page = &drawing.pages[0];
    let end = |end: End| match end {
        End::Node(at) => page.nodes[at].label.id.to_string(),
        other => format!("{other:?}"),
    };
    let links: Vec<(&str, LinkKind, String, String)> =
        page.links.iter().map(|link| (link.label.id.as_ref(), link.kind, end(link.from), end(link.to))).collect();
    let is = |id: &'static str, kind, from: &str, to: &str| (id, kind, from.to_owned(), to.to_owned());
    let expected = [
        is("flow_1_11", LinkKind::Sequence(Condition::Expression), "activity_1_1", "activity_1_2"),
        is("flow_1_12", LinkKind::Sequence(Condition::Default), "activity_1_1", "gateway_1_3"),
        is("flow_1_13", LinkKind::Sequence(Condition::Default), "gateway_1_3", "activity_1_2"),
        is("flow_1_14", LinkKind::Data, "data_1_4", "activity_1_1"),
        is("flow_1_15", LinkKind::Data, "activity_1_2", "data_1_4"),
        is("flow_1_16", LinkKind::Sequence(Condition::None), "activity_1_2", "activity_1_2"),
        is("flow_1_17", LinkKind::Association(Direction::None), "artifact_1_5", "activity_1_1"),
        is("flow_1_18", LinkKind::Association(Direction::One), "artifact_1_5", "activity_1_2"),
        is("flow_1_19", LinkKind::Association(Direction::Both), "data_1_4", "artifact_1_5"),
    ];
    let mut links = links;
    links.sort_by_key(|(id, ..)| *id);
    assert_eq!(links, expected);
}

fn make_object(shape: u32) -> super::model::Data {
    data(shape, "D", DataKind::Object { is_collection: false, state: text(""), shared: None })
}

#[test]
fn pools_and_lanes_are_read_back() {
    let pool = Key::PoolProcess { page: 1, shape: 1 };
    let participant = |shape, name, process, is_many| Participant { common: common(key(shape), name), process, is_many };
    let collaboration = Collaboration {
        common: common(Key::Collaboration(1), ""),
        participants: vec![participant(1, "P", Some(pool), true), participant(2, "Q", None, false)],
        flows: vec![MessageFlow { common: common(key(20), "Ask"), source: key(5), target: key(2), message: None }],
        artifacts: Vec::new(),
        page_rows: Vec::new(),
    };
    let lane = |shape, name, members| Lane { common: common(key(shape), name), members };
    let content = Scope {
        lanes: vec![lane_set("", vec![lane(3, "Sales", vec![key(5)]), lane(4, "Stock", Vec::new())])],
        nodes: vec![task(5, "T")],
        ..Scope::default()
    };
    let alone = process(Key::PageProcess(1), "Page-1", Scope { nodes: vec![task(6, "U")], ..Scope::default() });
    let file = drawn(file(vec![page(1, Plane::Collaboration, Some(collaboration), vec![alone, process(pool, "", content)])]));
    let drawing = read_back(&file);
    let pools: Vec<_> = drawing.pages[0].pools.iter().map(|pool| (pool.label.name.as_ref(), pool.many, pool.lanes.len())).collect();
    assert_eq!(pools, [("P", true, 2), ("Q", false, 1)]);
    assert_eq!(drawing.pages[0].pools[0].lanes.iter().map(|lane| lane.label.name.as_ref()).collect::<Vec<_>>(), ["Sales", "Stock"]);
    assert_eq!((drawing.pages[0].links[0].kind, drawing.pages[0].links[0].to), (LinkKind::Message, End::Pool(1)));

    let root = root(&file);
    assert_eq!(by_id(&root, "pool_1_1").attr("processRef"), Some("process_1_1"));
    assert_eq!((by_id(&root, "pool_1_2").attr("processRef"), by_id(&root, "pool_1_2").children.len()), (None, 0));
    assert_eq!(by_id(&root, "pool_1_1").child("participantMultiplicity").unwrap().attr("maximum"), Some("2"));
    assert_eq!(texts_of(by_id(&root, "lane_1_3"), "bpmn:flowNodeRef"), ["activity_1_5"]);
    assert_eq!(by_id(&root, "process_1_1_lanes").elements().count(), 2);
    assert_eq!(all(&root, "bpmndi:BPMNPlane")[0].attr("bpmnElement"), Some("collaboration_1"));
}

#[test]
fn data_joined_to_a_flow_is_two_associations_and_one_edge_that_names_no_element() {
    let mut steps = vec![task(1, "T"), task(2, "U")];
    steps[0].outputs = vec![data_flow(9, 3, true)];
    steps[1].inputs = vec![data_flow(9, 3, true)];
    let mut file = one_process(Scope { nodes: steps, data: vec![make_object(3)], flows: vec![flow(4, 1, 2)], ..Scope::default() });
    let mut line = edge(key(9), &[(1.0, 1.0), (2.0, 2.0)]);
    (line.names_element, line.from, line.to) = (false, Some(key(3)), Some(key(4)));
    file.pages[0].diagram.edges.push(line);
    let root = root(&file);
    let (out, into) = (by_id(&root, "flow_1_9_output"), by_id(&root, "flow_1_9_input"));
    let ends = |el| (texts_of(el, "bpmn:sourceRef"), texts_of(el, "bpmn:targetRef"));
    let one = |id: &str| vec![id.to_owned()];
    assert_eq!((out.local(), ends(out)), ("dataOutputAssociation", (one("flow_1_9_output_port"), one("data_1_3"))));
    assert_eq!((into.local(), ends(into)), ("dataInputAssociation", (one("data_1_3"), one("flow_1_9_input_port"))));
    assert_eq!(by_id(&root, "flow_1_9_output_port").local(), "dataOutput");
    assert_eq!(by_id(&root, "flow_1_9_input_port").local(), "dataInput");
    let line = by_id(&root, "flow_1_9_di");
    assert_eq!(["bpmnElement", "sourceElement", "targetElement"].map(|name| line.attr(name)), [None, Some("data_1_3_di"), Some("flow_1_4_di")]);

    // It is read back as the one line it was.
    let drawing = diacraft_bpmn::read(written(&file).as_bytes(), 1 << 28).unwrap();
    let links: Vec<_> = drawing.pages[0].links.iter().map(|link| (link.label.id.as_ref(), link.kind, link.from, link.to)).collect();
    let sequence = LinkKind::Sequence(Condition::None);
    let association = LinkKind::Association(Direction::One);
    assert_eq!(links, [("flow_1_4", sequence, End::Node(0), End::Node(1)), ("flow_1_9", association, End::Node(2), End::Flow(0))]);
    assert_eq!((drawing.notes.iter().map(|(class, _)| class).collect::<Vec<_>>(), drawing.passed_over), (vec![class::UNITS_USED], 0));
}

/// Nothing of a file that DiaCraft wrote is passed over when it is read: the resources and who has which role, the type of a pool's process and the notes of a sub-process's page are taken. So
/// a drawing that is exported to its file a second time asks about nothing else.
#[test]
fn a_file_that_diacraft_wrote_holds_no_detail_but_what_the_reader_does_not_take_yet() {
    let text = written(&everything());
    let taken = ["<bpmn:resource ", "<bpmn:performer ", "<bpmn:resourceRole ", " processType=", " documentation="];
    let counts = taken.map(|what| u64::try_from(text.matches(what).count()).unwrap());
    assert_eq!(counts, [3, 2, 8, 1, 1]);
    let drawing = diacraft_bpmn::read(text.as_bytes(), 1 << 28).unwrap();
    assert_eq!((drawing.passed_over, drawing.calls_elsewhere), (0, 0));
    assert_eq!(drawing.resources.len(), 3);
    // The envelope is that of the message, and the data on the flow is one line.
    let links = drawing.pages[0].links.iter();
    let envelopes: Vec<_> = links.clone().filter_map(|link| Some((link.label.id.as_ref(), link.envelope.as_ref()?.label.id.as_ref()))).collect();
    assert_eq!(envelopes, [("flow_1_40", "message_1_91")]);
    assert_eq!(links.filter(|link| matches!(link.to, End::Flow(_))).map(|link| link.label.id.as_ref()).collect::<Vec<_>>(), ["flow_1_61"]);
}
