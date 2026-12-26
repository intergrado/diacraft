//! Each limit of a model: at its value it is taken, and one above it is refused in words that name the count and the limit.

use diacraft_sim::limits::{
    MAX_FLOWS, MAX_MESSAGES, MAX_NAME_CHARS, MAX_NEEDS, MAX_NEEDS_EACH, MAX_NESTING, MAX_NODES, MAX_PROCESSES, MAX_RESOURCES,
};
use diacraft_sim::{
    Activity, Flow, FlowRule, Gateway, How, Kind, Level, Message, Model, Need, Needs, Node, NodeData, NodeId, NotRun, Process, ProcessId,
    RefusalKind, Resource, ResourceId, Run, Scenario, TimeUnit, Trigger, check,
};

/// A process of `Start`, which gets one token, and nothing after it.
fn start() -> (Model, Scenario) {
    let mut model = Model { processes: vec![Process { name: "Orders".to_owned() }], ..Model::default() };
    let mut scenario =
        Scenario { unit: TimeUnit::Minute, duration: None, warm_up: None, seed: 1, nodes: Vec::new(), flows: Vec::new(), resources: Vec::new() };
    add(&mut model, &mut scenario, None, "Start", Kind::Start(Trigger::None));
    scenario.nodes[0].arrivals = Some(1);
    (model, scenario)
}

fn add(model: &mut Model, scenario: &mut Scenario, parent: Option<NodeId>, name: &str, kind: Kind) -> NodeId {
    model.nodes.push(Node { name: name.to_owned(), process: ProcessId(0), parent, kind });
    scenario.nodes.push(NodeData::default());
    NodeId(u32::try_from(model.nodes.len()).unwrap() - 1)
}

fn join(model: &mut Model, scenario: &mut Scenario, from: NodeId, to: NodeId) {
    model.flows.push(Flow { from, to, rule: FlowRule::Always });
    scenario.flows.push(None);
}

/// Asserts that `at_limit` is taken, and that `above` is refused as `kind` in the words of `found` and `most`.
fn holds(kind: RefusalKind, level: Level, make: impl Fn(usize) -> (Model, Scenario), limit: usize, words: &str) {
    let (model, scenario) = make(limit);
    assert!(check(&model, &scenario, level).is_ok(), "{limit}");
    let (model, scenario) = make(limit + 1);
    let refusal = check(&model, &scenario, level).unwrap_err();
    assert_eq!((refusal.kind, refusal.words.as_str()), (kind, words));
    assert_eq!(Run::new(model, scenario, level), Err(NotRun::Refused(refusal)));
}

/// `Start` and tasks after it, `nodes` elements in all.
fn chain(nodes: usize) -> (Model, Scenario) {
    let (mut model, mut scenario) = start();
    let mut last = NodeId(0);
    while model.nodes.len() < nodes {
        let next = add(&mut model, &mut scenario, None, "Work", Kind::Activity(Activity::default()));
        join(&mut model, &mut scenario, last, next);
        last = next;
    }
    (model, scenario)
}

#[test]
fn a_process_has_up_to_5000_elements() {
    holds(RefusalKind::Elements, Level::Validation, chain, MAX_NODES, "This process has 5,001 elements. A simulation takes up to 5,000.");
    let (model, scenario) = chain(MAX_NODES);
    assert_eq!(check(&model, &scenario, Level::Validation), Ok(Vec::new()));
    let (model, scenario) = chain(6_000);
    assert_eq!(check(&model, &scenario, Level::Time).unwrap_err().to_string(), "This process has 6,000 elements. A simulation takes up to 5,000.");
}

#[test]
fn a_process_has_up_to_8000_sequence_flows() {
    let between_two = |flows: usize| {
        let (mut model, mut scenario) = start();
        let to = add(&mut model, &mut scenario, None, "Join", Kind::Gateway(Gateway::Parallel));
        for _ in 0..flows {
            join(&mut model, &mut scenario, NodeId(0), to);
        }
        (model, scenario)
    };
    holds(RefusalKind::Flows, Level::Validation, between_two, MAX_FLOWS, "This process has 8,001 sequence flows. A simulation takes up to 8,000.");
    let (model, scenario) = between_two(MAX_FLOWS);
    assert_eq!(check(&model, &scenario, Level::Validation), Ok(Vec::new()));
}

#[test]
fn a_process_has_up_to_8000_message_flows() {
    let told = |messages: usize| {
        let (mut model, scenario) = chain(2);
        model.messages = vec![Message { from: NodeId(1), to: NodeId(0) }; messages];
        (model, scenario)
    };
    let words = "This process has 8,001 message flows. A simulation takes up to 8,000.";
    holds(RefusalKind::MessageFlows, Level::Validation, told, MAX_MESSAGES, words);
}

#[test]
fn there_are_up_to_256_processes() {
    let pools = |processes: usize| {
        let (mut model, scenario) = start();
        model.processes = vec![Process::default(); processes];
        (model, scenario)
    };
    holds(RefusalKind::Processes, Level::Validation, pools, MAX_PROCESSES, "This process has 257 processes. A simulation takes up to 256.");
}

#[test]
fn up_to_32_sub_processes_stand_in_each_other() {
    let nested = |depth: usize| {
        let (mut model, mut scenario) = start();
        let mut parent = None;
        for _ in 0..depth {
            parent = Some(add(&mut model, &mut scenario, parent, "In", Kind::SubProcess(Activity::default())));
        }
        add(&mut model, &mut scenario, parent, "Work", Kind::Activity(Activity::default()));
        (model, scenario)
    };
    let words = "This process has 33 sub-processes in each other. A simulation takes up to 32.";
    holds(RefusalKind::Nesting, Level::Validation, nested, MAX_NESTING, words);
}

/// A letter with an accent is one character of two bytes.
#[test]
fn every_name_has_up_to_255_characters() {
    type Put = fn(&mut Model, &mut Scenario, String);
    let places: [Put; 5] = [
        |model, _, name| model.processes[0].name = name,
        |model, _, name| model.nodes[0].name = name,
        |model, _, name| model.nodes[0].kind = Kind::Start(Trigger::Signal(name)),
        |model, _, name| model.nodes[1].kind = Kind::Throw(Trigger::Link(name)),
        |_, scenario, name| scenario.resources[0].name = name,
    ];
    for put in places {
        let named = |characters: usize| {
            let (mut model, mut scenario) = chain(2);
            scenario.resources = resources(1);
            put(&mut model, &mut scenario, "é".repeat(characters));
            (model, scenario)
        };
        let words = "This process has a name of 256 characters. A simulation takes up to 255.";
        holds(RefusalKind::Name, Level::Resources, named, MAX_NAME_CHARS, words);
    }
}

fn resources(count: usize) -> Vec<Resource> {
    vec![Resource { name: "Clerk".to_owned(), quantity: 1, fixed_cost: 0.0, unit_cost: 0.0 }; count]
}

#[test]
fn a_scenario_has_up_to_256_resources() {
    let with = |count: usize| {
        let (model, mut scenario) = start();
        scenario.resources = resources(count);
        (model, scenario)
    };
    holds(RefusalKind::Resources, Level::Resources, with, MAX_RESOURCES, "This process has 257 resources. A simulation takes up to 256.");
    // A level that reads no resources does not count them.
    let (model, scenario) = with(MAX_RESOURCES + 1);
    assert_eq!(check(&model, &scenario, Level::Time), Ok(Vec::new()));
}

#[test]
fn all_activities_together_have_up_to_20000_needs() {
    let with = |needs: usize| {
        let (model, mut scenario) = chain(needs.div_ceil(MAX_NEEDS_EACH) + 1);
        scenario.resources = resources(1);
        let mut left = needs;
        for data in &mut scenario.nodes {
            let each = left.min(MAX_NEEDS_EACH);
            left -= each;
            data.needs = Some(Needs { how: How::Any, of: vec![Need { resource: ResourceId(0), quantity: 1 }; each] });
        }
        assert_eq!(left, 0);
        (model, scenario)
    };
    let words = "This process has 20,001 needs of resources. A simulation takes up to 20,000.";
    holds(RefusalKind::Needs, Level::Resources, with, MAX_NEEDS, words);
}

/// Those that stop a run are among the thousand, though every one of them stands behind a thousand warnings.
#[test]
fn a_check_tells_up_to_1000_findings() {
    let (mut model, mut scenario) = start();
    for _ in 0..1_500 {
        add(&mut model, &mut scenario, None, "Lost", Kind::Throw(Trigger::None));
    }
    let jump = add(&mut model, &mut scenario, None, "Jump", Kind::Throw(Trigger::Link("away".to_owned())));
    let found = check(&model, &scenario, Level::Validation).unwrap();
    assert_eq!(found.len(), 1_000);
    assert_eq!(found[999].words, "No link event catches Jump.");
    assert_eq!(found[999].at, diacraft_sim::Place::Node(jump));
    assert_eq!(Run::new(model, scenario, Level::Validation), Err(NotRun::Stopped(found)));
}
