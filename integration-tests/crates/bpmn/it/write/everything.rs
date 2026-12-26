//! One file that holds every element the writer makes, each kind once with everything that can stand in it.

use diacraft_container::xml::{El, parse};

use super::make::{
    activity, common, data, data_flow, drawn, edge, event, file, flow, full, key, lane_set, node, object, page, process, resource, task, text,
};
use super::model::{
    Artifact, Bounds, Called, Collaboration, DataKind, Direction, Expression, File, Gateway, Key, Lane, MessageFlow, Node, NodeKind, Participant,
    Plane, Position, Repeats, Role, RoleKind, Row, Scope, SubProcess, Task, Trigger, Work,
};

const POOL: Key = Key::PoolProcess { page: 1, shape: 2 };

/// The relationship that stands last in the file.
pub fn last() -> El {
    let text = r#"<bpmn:relationship xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" id="relationship_bpsim" type="BPSimData"><bpmn:source>definitions</bpmn:source><bpmn:target>definitions</bpmn:target></bpmn:relationship>"#;
    parse(text.as_bytes()).unwrap()
}

pub fn everything() -> File {
    let mut collaboration = Collaboration {
        common: full(Key::Collaboration(1), ""),
        participants: vec![
            Participant { common: full(key(2), "Shop"), process: Some(POOL), is_many: true },
            Participant { common: common(key(3), "Bank"), process: None, is_many: false },
        ],
        flows: vec![MessageFlow { common: full(key(40), "Bill"), source: key(20), target: key(3), message: Some(key(91)) }],
        artifacts: artifacts(50, 20),
        page_rows: vec![Row { name: text("BpmnVersion"), value: Some(text("1.2")), ..Row::default() }],
    };
    let leader = Key::Leader { page: 1, shape: 50 };
    collaboration.artifacts.push(Artifact::Association { common: common(leader, ""), source: key(50), target: key(3), direction: Direction::None });
    let mut pool = process(POOL, "Order", shop());
    pool.common = full(POOL, "Order");
    pool.is_public = Some(false);
    let embedded = page(2, Plane::Activity(key(28)), None, Vec::new());
    let own = process(Key::PageProcess(1), "Page-1", Scope { nodes: vec![task(80, "Alone")], ..Scope::default() });
    let mut whole = file(vec![page(1, Plane::Collaboration, Some(collaboration), vec![own, pool]), embedded]);
    whole.name = text("Orders");
    whole.resources =
        vec![resource(Key::Resource(1), "Clerk", false), resource(Key::Resource(3), "Printer", true), resource(Key::OtherResource(1), "Boss", false)];
    whole.messages = vec![full(key(90), "Reminder"), full(key(91), "Invoice")];
    look(drawn(whole))
}

/// What the diagrams of `whole` say beside the places.
fn look(mut whole: File) -> File {
    whole.pages[1].diagram.documentation = text("How it is paid");
    let diagram = &mut whole.pages[0].diagram;
    // An envelope stands on its flow.
    diagram.shapes.retain(|shape| shape.of != key(91));
    let label = Bounds { x: 10.0, y: 20.5, width: 30.0, height: 12.0 };
    for shape in &mut diagram.shapes {
        shape.label = Some(Some(label));
        shape.look.fill = Some([255, 204, 0]);
        shape.look.line = Some([0, 51, 102]);
        shape.look.text = Some([1, 2, 3]);
        shape.is_horizontal = [2, 3, 4, 5].map(key).contains(&shape.of).then_some(true);
        shape.is_expanded = (22..=28).map(key).any(|one| one == shape.of).then_some(shape.of != key(28));
        shape.has_marker = (shape.of == key(21)).then_some(true);
    }
    for edge in &mut diagram.edges {
        edge.label = Some(Some(label));
        edge.look.line = Some([0, 51, 102]);
        edge.is_initiating = (edge.key == key(40)).then_some(true);
        edge.name = text(if edge.key == key(52) { "see" } else { "" });
        edge.to = (edge.key == key(62)).then_some(key(20));
        edge.from = (edge.key == key(63)).then_some(key(20));
    }
    let mut half = edge(key(61), &[(5.0, 5.0), (6.0, 6.0)]);
    (half.names_element, half.from, half.to) = (false, Some(key(74)), Some(key(41)));
    diagram.edges.push(half);
    whole
}

/// An annotation, a group and an association of the two IDs from `first` on, the last one to the shape `to`.
fn artifacts(first: u32, to: u32) -> Vec<Artifact> {
    vec![
        Artifact::Annotation { common: full(key(first), ""), text: text("Mind this") },
        Artifact::Group { common: full(key(first + 1), ""), value: text("Review") },
        Artifact::Association { common: full(key(first + 2), ""), source: key(first), target: key(to), direction: Direction::One },
    ]
}

fn full_node(shape: u32, name: &str, kind: NodeKind) -> Node {
    Node { common: full(key(shape), name), ..node(shape, name, kind) }
}

/// The content of the pool.
fn shop() -> Scope {
    let lane = |shape, name, members: &[u32]| Lane { common: full(key(shape), name), members: members.iter().map(|one| key(*one)).collect() };
    let mut flows = vec![flow(41, 10, 20), flow(42, 20, 21), flow(43, 21, 22), flow(44, 22, 11), flow(45, 22, 26), flow(46, 21, 24)];
    for flow in &mut flows {
        flow.common = full(flow.common.key, "next");
    }
    flows[1].condition = Some(Expression { text: text("x > 1"), language: text("urn:words") });
    let port = |shape, name, is_input| {
        let (is_collection, state) = (true, text("new"));
        let kind = if is_input { DataKind::Input { is_collection, state } } else { DataKind::Output { is_collection, state } };
        data(shape, name, kind)
    };
    let mut all = vec![
        data(70, "Order", DataKind::Object { is_collection: true, state: text("paid"), shared: Some(text("order")) }),
        port(71, "Wish", true),
        port(72, "Parcel", false),
        data(73, "CRM", DataKind::Store { shared: None }),
        object(74, "Slip", ""),
    ];
    for data in &mut all {
        data.common = full(data.common.key, &data.common.name.clone());
    }
    Scope {
        lanes: vec![lane_set("", vec![lane(4, "Sales", &[10, 20, 21, 22, 11]), lane(5, "Stock", &[])])],
        nodes: steps(),
        data: all,
        flows,
        artifacts: artifacts(53, 20),
    }
}

fn steps() -> Vec<Node> {
    let mut start = full_node(10, "Order in", event(Position::Start, &[Trigger::Message]));
    start.outputs = vec![data_flow(60, 70, false), data_flow(61, 74, true)];
    let mut work = full_node(20, "Pay", activity(Work::Task { task: Task::Script, script: text("x = 1") }));
    work.inputs = vec![data_flow(62, 70, false), data_flow(61, 74, true)];
    work.outputs = vec![data_flow(63, 73, false)];
    work.default = Some(key(42));
    work.roles = roles();
    if let NodeKind::Activity { repeats, is_compensation, .. } = &mut work.kind {
        (*repeats, *is_compensation) = (Repeats::Standard, true);
    }
    let mut way = full_node(21, "Paid?", NodeKind::Gateway(Gateway::Exclusive));
    way.default = Some(key(43));
    let mut timer = node(27, "Late", event(Position::IntermediateNonInterrupting, &[Trigger::Timer]));
    if let NodeKind::Event { attached_to, .. } = &mut timer.kind {
        *attached_to = Some(key(20));
    }
    let mut end = full_node(11, "Done", event(Position::End, &[Trigger::Message, Trigger::Signal]));
    end.inputs = vec![data_flow(64, 70, false)];
    let sub = |sort, content| activity(Work::SubProcess { sort, is_triggered: false, content, page_rows: Vec::new() });
    let mut pack = full_node(22, "Pack", sub(SubProcess::Plain, pack()));
    pack.inputs = vec![data_flow(65, 70, false)];
    pack.outputs = vec![data_flow(66, 73, false)];
    pack.roles = roles();
    if let NodeKind::Activity { repeats, .. } = &mut pack.kind {
        *repeats = Repeats::Sequential;
    }
    let mut paid = Scope::default();
    let inner = |shape| Key::Shape { page: 2, shape };
    paid.nodes.push(Node { common: common(inner(1), "Count"), ..task(1, "") });
    vec![
        start,
        work,
        way,
        timer,
        end,
        pack,
        node(24, "Deal", sub(SubProcess::Transaction, Scope::default())),
        node(25, "Odds", sub(SubProcess::AdHoc { in_sequence: true }, Scope::default())),
        node(26, "Sign", activity(Work::Call(Called::GlobalTask(Task::User)))),
        node(28, "Cash", sub(SubProcess::Plain, paid)),
        node(12, "Jump", event(Position::IntermediateThrowing, &[Trigger::Link])),
        node(13, "If", event(Position::Intermediate, &[Trigger::Conditional])),
        node(14, "Any", NodeKind::Gateway(Gateway::ParallelEventStart)),
    ]
}

fn roles() -> Vec<Role> {
    let of = |kind, resource| Role { kind, resource };
    vec![
        of(RoleKind::Informed, Key::Resource(3)),
        of(RoleKind::Responsible, Key::Resource(1)),
        of(RoleKind::Accountable, Key::OtherResource(1)),
        of(RoleKind::Consulted, Key::Resource(1)),
        of(RoleKind::Simulation, Key::Resource(3)),
    ]
}

/// The content of the sub-process that holds everything.
fn pack() -> Scope {
    Scope {
        lanes: vec![lane_set("Desk", vec![Lane { common: common(key(6), "One"), members: vec![key(30)] }])],
        nodes: vec![task(30, "Wrap"), node(31, "", event(Position::End, &[]))],
        data: vec![object(75, "Order", "order")],
        flows: vec![flow(47, 30, 31)],
        artifacts: artifacts(56, 30),
    }
}
