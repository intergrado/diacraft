//! A file that holds every element which may have details, and where each of them has its entry.

use std::collections::HashMap;

use super::super::model::{
    Artifact, Called, Collaboration, Common, DataKind, Direction, Expression, Lane, MessageFlow, Participant, Plane, Role, RoleKind, SubProcess,
};
use super::super::{drawn, file, page, process};
use super::*;

const POOL: Key = Key::PoolProcess { page: 1, shape: 2 };

/// Whose entry it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Holder {
    File,
    Resource,
    Lanes,
    Of(Key),
}

/// An element of a written file that may have details.
pub struct Place<'e> {
    pub holder: Holder,
    pub of: Of,
    pub el: &'e El,
}

/// A file with every element that may have details and none that the drawing says otherwise: no line to data and no role.
pub fn whole() -> File {
    let flow_of_messages = MessageFlow { common: make::common(key(40), "Bill"), source: key(20), target: key(3), message: None };
    let collaboration = Collaboration {
        common: make::common(Key::Collaboration(1), ""),
        participants: vec![
            Participant { common: make::common(key(2), "Shop"), process: Some(POOL), is_many: true },
            Participant { common: make::common(key(3), "Bank"), process: None, is_many: false },
        ],
        flows: vec![flow_of_messages],
        artifacts: vec![
            Artifact::Annotation { common: make::common(key(50), ""), text: text("Mind this") },
            Artifact::Group { common: make::common(key(51), ""), value: text("Review") },
            Artifact::Association { common: make::common(key(52), ""), source: key(50), target: key(20), direction: Direction::One },
        ],
        page_rows: Vec::new(),
    };
    let mut whole = file(vec![page(1, Plane::Collaboration, Some(collaboration), vec![process(POOL, "Shop", shop())])]);
    whole.resources = vec![make::resource(Key::Resource(1), "Clerk", false)];
    let mut whole = drawn(whole);
    let named = [(Key::Definitions, "Whole"), (POOL, "Shop"), (Key::Collaboration(1), "Talk")].map(|(key, id)| (key, text(id)));
    let shapes: Vec<Key> = commons(&mut whole).into_iter().map(|common| common.key).collect();
    let shapes = shapes.into_iter().filter_map(|key| if let Key::Shape { shape, .. } = key { Some((key, text(&format!("K{shape}")))) } else { None });
    whole.kept = named.into_iter().chain(shapes).collect();
    whole
}

/// The content of the pool.
fn shop() -> Scope {
    let work = |shape, task| node(shape, "Work", make::activity(Work::Task { task, script: text("") }));
    let tasks = [Task::Plain, Task::Service, Task::Send, Task::Receive, Task::User, Task::Manual, Task::Script, Task::BusinessRule];
    let mut steps: Vec<Node> = (20..).zip(tasks).map(|(shape, task)| work(shape, task)).collect();
    for (step, sort) in steps.iter_mut().zip([Repeats::Standard, Repeats::Parallel, Repeats::Sequential]) {
        if let NodeKind::Activity { repeats, .. } = &mut step.kind {
            *repeats = sort;
        }
    }
    let sub = |shape, sort, nodes| {
        let content = Scope { nodes, ..Scope::default() };
        node(shape, "", make::activity(Work::SubProcess { sort, is_triggered: false, content, page_rows: Vec::new() }))
    };
    steps.push(sub(28, SubProcess::Plain, vec![task(80, "Inside")]));
    steps.push(sub(29, SubProcess::Transaction, Vec::new()));
    steps.push(sub(30, SubProcess::AdHoc { in_sequence: true }, Vec::new()));
    let called = [Task::Plain, Task::User, Task::Script, Task::BusinessRule, Task::Manual];
    steps.extend((31..).zip(called).map(|(shape, task)| node(shape, "Call", make::activity(Work::Call(Called::GlobalTask(task))))));
    let gateways = [Gateway::Exclusive, Gateway::Inclusive, Gateway::Parallel, Gateway::Complex, Gateway::EventBased];
    steps.extend((10..).zip(gateways).map(|(shape, gateway)| node(shape, "", NodeKind::Gateway(gateway))));
    let events: [(Position, &[Trigger]); 11] = [
        (Position::Start, &[Trigger::Message, Trigger::Timer]),
        (Position::Intermediate, &[Trigger::Timer]),
        (Position::Intermediate, &[Trigger::Conditional]),
        (Position::End, &[Trigger::Error]),
        (Position::End, &[Trigger::Escalation]),
        (Position::IntermediateThrowing, &[Trigger::Compensation]),
        (Position::IntermediateThrowing, &[Trigger::Link]),
        (Position::End, &[Trigger::Signal, Trigger::Message]),
        (Position::End, &[Trigger::Terminate]),
        (Position::End, &[Trigger::Cancel]),
        (Position::Intermediate, &[Trigger::Timer]),
    ];
    steps.extend((60..).zip(events).map(|(shape, (position, triggers))| node(shape, "At", event(position, triggers))));
    if let Some(NodeKind::Event { attached_to, .. }) = steps.last_mut().map(|step| &mut step.kind) {
        *attached_to = Some(key(20));
    }
    let mut flows = vec![flow(41, 20, 10), flow(42, 10, 21), flow(43, 10, 22), flow(44, 21, 11), flow(45, 22, 11), flow(46, 11, 23)];
    flows[1].condition = Some(Expression { text: text("x > 1"), language: text("") });
    flows[2].condition = Some(Expression { text: text("x < 1"), language: text("urn:words") });
    Scope {
        lanes: vec![make::lane_set("", vec![Lane { common: make::common(key(4), "Desk"), members: vec![key(20), key(21)] }])],
        nodes: steps,
        data: vec![
            make::data(72, "Order", DataKind::Object { is_collection: true, state: text("paid"), shared: None }),
            make::data(73, "Books", DataKind::Store { shared: None }),
        ],
        flows,
        artifacts: Vec::new(),
    }
}

/// Everything in `file` that has settings of its own beside the file, the resources and the lane sets.
pub fn commons(file: &mut File) -> Vec<&mut Common> {
    let mut found = Vec::new();
    for page in &mut file.pages {
        if let Some(Collaboration { common, participants, flows, artifacts, .. }) = &mut page.collaboration {
            found.push(common);
            found.extend(participants.iter_mut().map(|participant| &mut participant.common));
            found.extend(flows.iter_mut().map(|flow| &mut flow.common));
            found.extend(artifacts.iter_mut().map(common_of));
        }
        for process in &mut page.processes {
            found.push(&mut process.common);
            in_scope(&mut process.content, &mut found);
        }
    }
    found
}

fn in_scope<'f>(scope: &'f mut Scope, found: &mut Vec<&'f mut Common>) {
    found.extend(scope.lanes.iter_mut().flat_map(|set| &mut set.lanes).map(|lane| &mut lane.common));
    for Node { common, kind, .. } in &mut scope.nodes {
        found.push(common);
        if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = kind {
            in_scope(content, found);
        }
    }
    found.extend(scope.data.iter_mut().map(|data| &mut data.common));
    found.extend(scope.flows.iter_mut().map(|flow| &mut flow.common));
    found.extend(scope.artifacts.iter_mut().map(common_of));
}

fn common_of(artifact: &mut Artifact) -> &mut Common {
    match artifact {
        Artifact::Annotation { common, .. } | Artifact::Group { common, .. } | Artifact::Association { common, .. } => common,
    }
}

/// `file` with the entries `parts`, each of which names all root elements of the file.
pub fn put(file: &File, parts: Vec<(Holder, Part)>) -> File {
    let mut whole = file.clone();
    let names = super::maker::names_of(&whole.roots);
    let mut entries: HashMap<Holder, Vec<Part>> = HashMap::new();
    for (holder, part) in parts {
        entries.entry(holder).or_default().push(part);
    }
    let mut of = |holder| Arc::new(Settings { parts: entries.remove(&holder).unwrap_or_default(), names: names.clone() });
    whole.settings = of(Holder::File);
    whole.resources[0].settings = of(Holder::Resource);
    whole.pages[0].processes[0].content.lanes[0].settings = of(Holder::Lanes);
    for common in commons(&mut whole) {
        common.settings = of(Holder::Of(common.key));
    }
    say_with_the_drawing(&mut whole);
    whole
}

/// Lets the drawing of `file` say what the kept details of its steps say with it, as one that was opened does: the rows of an activity name the one resource there is when a kept role does, and
/// after its own triggers an event has those of the definitions at the root that it refers to.
pub fn say_with_the_drawing(file: &mut File) {
    let named = |root: &Root| {
        let el = root.settings.parts[0].details.as_ref()?.elements().next()?;
        Some((el.attr("id")?.to_owned(), trigger(el.local())?))
    };
    let definitions: HashMap<String, Trigger> = file.roots.iter().filter_map(named).collect();
    let mut open: Vec<&mut Scope> = file.pages.iter_mut().flat_map(|page| &mut page.processes).map(|process| &mut process.content).collect();
    while let Some(scope) = open.pop() {
        for Node { common, kind, roles, .. } in &mut scope.nodes {
            let details = common.settings.parts.iter().find(|part| part.of == Of::Element).and_then(|part| part.details.as_ref());
            if details.is_some_and(|details| details.elements().any(names_a_resource)) {
                *roles = vec![Role { kind: RoleKind::Responsible, resource: Key::Resource(1) }];
            }
            match kind {
                NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } => open.push(content),
                NodeKind::Event { triggers, .. } => {
                    let references = details.into_iter().flat_map(El::elements).filter(|child| child.is("eventDefinitionRef"));
                    triggers.extend(references.filter_map(|child| definitions.get(child.text().trim())));
                }
                _ => {}
            }
        }
    }
}

/// Whether `el` is a role that names a resource.
pub fn names_a_resource(el: &El) -> bool {
    el.elements().any(|child| child.is("resourceRef"))
}

/// The elements of `root`, a file of [`whole`] as it is written, that may have details, in their order.
pub fn places<'e>(root: &'e El, file: &File) -> Vec<Place<'e>> {
    let mut known: HashMap<String, (Holder, Of)> = HashMap::new();
    for (key, id) in &file.kept {
        let holder = if *key == Key::Definitions { Holder::File } else { Holder::Of(*key) };
        known.insert(id.to_string(), (holder, Of::Element));
        for ending in ["object", "store", "called", "value"] {
            known.insert(format!("{id}_{ending}"), (holder, Of::Behind));
        }
    }
    for id in ["resource_1", "Clerk"] {
        known.insert(id.to_owned(), (Holder::Resource, Of::Element));
    }
    let mut found = Vec::new();
    visit(root, None, &known, &mut found);
    found
}

fn visit<'e>(el: &'e El, round: Option<(Holder, &'e El)>, known: &HashMap<String, (Holder, Of)>, found: &mut Vec<Place<'e>>) {
    let own = el.attr("id").and_then(|id| known.get(id)).copied();
    let at = own.or_else(|| round.and_then(|(holder, round)| beside(el, holder, round)));
    found.extend(at.map(|(holder, of)| Place { holder, of, el }));
    for child in el.elements().filter(|child| child.prefix() == "bpmn") {
        visit(child, at.map(|(holder, _)| (holder, el)), known, found);
    }
}

/// Whose `el` is, an element without a row in `round`.
fn beside(el: &El, holder: Holder, round: &El) -> Option<(Holder, Of)> {
    let of = match el.local() {
        "laneSet" => return Some((Holder::Lanes, Of::Lanes)),
        "participantMultiplicity" => Of::Multiplicity,
        "standardLoopCharacteristics" | "multiInstanceLoopCharacteristics" => Of::Loop,
        "conditionExpression" => Of::Condition,
        "dataState" if round.is("dataObjectReference") => Of::State,
        name if name.ends_with("EventDefinition") && round.local().ends_with("Event") => {
            let before = round.elements().filter(|child| child.local().ends_with("EventDefinition"));
            let n = before.take_while(|child| !std::ptr::eq(*child, el)).count() + 1;
            Of::Definition { n: u32::try_from(n).unwrap(), kind: trigger(name).unwrap() }
        }
        _ => return None,
    };
    Some((holder, of))
}

/// What the definition `name` of an event is of. `None` for another element.
fn trigger(name: &str) -> Option<Trigger> {
    Some(match name {
        "messageEventDefinition" => Trigger::Message,
        "timerEventDefinition" => Trigger::Timer,
        "errorEventDefinition" => Trigger::Error,
        "escalationEventDefinition" => Trigger::Escalation,
        "cancelEventDefinition" => Trigger::Cancel,
        "compensateEventDefinition" => Trigger::Compensation,
        "conditionalEventDefinition" => Trigger::Conditional,
        "linkEventDefinition" => Trigger::Link,
        "signalEventDefinition" => Trigger::Signal,
        "terminateEventDefinition" => Trigger::Terminate,
        _ => return None,
    })
}
