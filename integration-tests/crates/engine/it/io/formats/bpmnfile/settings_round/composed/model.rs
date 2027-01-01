//! A BPMN file that nobody planned, with settings of other programs on everything in it that a drawing keeps them of.
//!
//! The file gives the standard's namespaces other prefixes than DiaCraft does, so that a setting may have any of DiaCraft's.

use diacraft_bpmn::model::{Of, Trigger};
use diacraft_container::xml::{El, Node};

use super::maker::{Maker, Wanted};
use super::meaning::Bound;

const SPACES: [(&str, &str); 4] = [
    ("xmlns", "http://www.omg.org/spec/BPMN/20100524/MODEL"),
    ("xmlns:pd", "http://www.omg.org/spec/BPMN/20100524/DI"),
    ("xmlns:pc", "http://www.omg.org/spec/DD/20100524/DC"),
    ("xmlns:pi", "http://www.omg.org/spec/DD/20100524/DI"),
];

const TASKS: [&str; 5] = ["task", "userTask", "serviceTask", "scriptTask", "manualTask"];
const GATEWAYS: [&str; 3] = ["exclusiveGateway", "inclusiveGateway", "parallelGateway"];
const LOOPS: [&str; 2] = ["standardLoopCharacteristics", "multiInstanceLoopCharacteristics"];

const DEFINITIONS: [(&str, Trigger); 3] =
    [("messageEventDefinition", Trigger::Message), ("timerEventDefinition", Trigger::Timer), ("signalEventDefinition", Trigger::Signal)];

const NAMES: [&str; 4] = ["", "Pay", "Check the order", "Größe"];

/// The size of a pool, and how far the top of one is from that of the next.
const POOL: [usize; 2] = [900, 260];
const NEXT_POOL: usize = 360;
/// Where the first pool begins, and how wide the strip of its name is.
const FIRST: usize = 100;
const STRIP: usize = 30;

/// A shape or an edge that the diagram has to show.
struct Drawn {
    id: String,
    figure: Figure,
    has_label: bool,
}

enum Figure {
    /// The place of the left upper corner, then the width and the height.
    Shape([usize; 4]),
    /// The points of an edge.
    Edge([[usize; 2]; 2]),
}

/// A step of a process.
struct Step {
    id: String,
    /// The box round it.
    at: [usize; 4],
    may_have_condition: bool,
}

struct Model {
    maker: Maker,
    has_diagram: bool,
    drawn: Vec<Drawn>,
}

impl Model {
    fn root(&mut self) -> El {
        let mut root = el("definitions", &SPACES);
        root.set_attr("id", "Defs");
        root.set_attr("targetNamespace", "http://example.com/pay");
        let mut scope: Vec<Bound> = vec![(String::new(), SPACES[0].1.to_owned())];
        self.maker.declare(&mut root, 5, false, &mut scope);
        let scope = self.maker.dress(&mut root, ("d", Of::Element), &scope);
        if self.maker.chance(2) {
            let mut resource = el("resource", &[("id", "Res"), ("name", "Clerk")]);
            self.maker.dress(&mut resource, ("r1", Of::Element), &scope);
            put(&mut root, resource);
        }
        let pools = self.maker.below(3);
        if pools > 0 {
            let collaboration = self.collaboration(pools, &scope);
            put(&mut root, collaboration);
        }
        for number in 1..=pools.max(1) {
            let process = self.process(number, pools > 0, &scope);
            put(&mut root, process);
        }
        if self.has_diagram {
            let diagram = self.diagram(if pools > 0 { "Co" } else { "Proc1" }, &scope);
            put(&mut root, diagram);
        }
        root
    }

    /// The pools, and what stands in none of them.
    fn collaboration(&mut self, pools: usize, scope: &[Bound]) -> El {
        let mut collaboration = el("collaboration", &[("id", "Co")]);
        let scope = self.maker.dress(&mut collaboration, ("p1", Of::Collaboration), scope);
        for number in 1..=pools {
            let id = format!("Pool{number}");
            let mut pool = el("participant", &[("id", &id), ("name", ["Shop", "Bank"][number - 1]), ("processRef", &format!("Proc{number}"))]);
            let inside = self.maker.dress(&mut pool, (&id, Of::Element), &scope);
            if self.maker.chance(2) {
                let mut many = el("participantMultiplicity", &[("maximum", "2")]);
                self.maker.dress(&mut many, (&id, Of::Multiplicity), &inside);
                put(&mut pool, many);
            }
            put(&mut collaboration, pool);
            self.show(&id, Figure::Shape([FIRST, top(number), POOL[0], POOL[1]]), false);
        }
        // The second step of a process is a task, and the one of the other pool stands right below it.
        if pools == 2 && self.has_diagram && self.maker.chance(2) {
            let name = self.maker.one(&NAMES);
            let mut flow = el("messageFlow", &[("id", "Letter"), ("sourceRef", "Step1_1"), ("targetRef", "Step2_1")]);
            say(&mut flow, name);
            self.maker.dress(&mut flow, ("Letter", Of::Element), &scope);
            put(&mut collaboration, flow);
            let [x, y, width, height] = place_of(1, 1, [100, 80]);
            let to = place_of(2, 1, [100, 80]);
            self.show("Letter", Figure::Edge([[x + width / 2, y + height], [to[0] + width / 2, to[1]]]), !name.is_empty());
        }
        collaboration
    }

    /// The process `number`, in the pool of that number or on the page.
    fn process(&mut self, number: usize, is_in_pool: bool, scope: &[Bound]) -> El {
        let mut process = el("process", &[("id", &format!("Proc{number}"))]);
        let holder = if is_in_pool { format!("Pool{number}") } else { "p1".to_owned() };
        let scope = self.maker.dress(&mut process, (&holder, Of::Process), scope);
        let count = 2 + self.maker.below(3);
        if is_in_pool {
            self.lanes(&mut process, number, count, &scope);
        }
        let steps: Vec<Step> = (0..count).map(|at| self.step(&mut process, [number, at], &scope)).collect();
        for (at, pair) in steps.windows(2).enumerate() {
            self.flow(&mut process, &format!("Flow{number}_{at}"), pair, &scope);
        }
        if self.has_diagram {
            self.beside(&mut process, number, &scope);
        }
        process
    }

    /// Up to two lanes in the pool `number`. All `steps` of its process stand in the first.
    fn lanes(&mut self, process: &mut El, number: usize, steps: usize, scope: &[Bound]) {
        let count = self.maker.below(3);
        if count == 0 {
            return;
        }
        let mut lanes = el("laneSet", &[("id", &format!("Lanes{number}"))]);
        let scope = self.maker.dress(&mut lanes, (&format!("Pool{number}"), Of::Lanes), scope);
        let height = POOL[1] / count;
        for at in 0..count {
            let id = format!("Lane{number}_{at}");
            let mut lane = el("lane", &[("id", &id), ("name", ["Front", "Back"][at])]);
            self.maker.dress(&mut lane, (&id, Of::Element), &scope);
            for step in (0..steps).filter(|_| at == 0) {
                put(&mut lane, El { children: vec![Node::Text(format!("Step{number}_{step}"))], ..el("flowNodeRef", &[]) });
            }
            put(&mut lanes, lane);
            self.show(&id, Figure::Shape([FIRST + STRIP, top(number) + at * height, POOL[0] - STRIP, height]), false);
        }
        put(process, lanes);
    }

    /// The step `at` of the process `number`: the first may be a start event, and the second is a task.
    fn step(&mut self, process: &mut El, [number, at]: [usize; 2], scope: &[Bound]) -> Step {
        let id = format!("Step{number}_{at}");
        let kind = match at {
            0 => self.maker.below(2),
            1 => 0,
            _ => [0, 2, 3][self.maker.below(3)],
        };
        let (word, size) = match kind {
            0 => (self.maker.one(&TASKS), [100, 80]),
            1 => ("startEvent", [36, 36]),
            2 => ("intermediateCatchEvent", [36, 36]),
            _ => (self.maker.one(&GATEWAYS), [50, 50]),
        };
        let name = self.maker.one(&NAMES);
        let mut step = el(word, &[("id", &id)]);
        say(&mut step, name);
        let inside = self.maker.dress(&mut step, (&id, Of::Element), scope);
        match kind {
            0 if self.maker.chance(2) => {
                let mut again = el(self.maker.one(&LOOPS), &[]);
                self.maker.dress(&mut again, (&id, Of::Loop), &inside);
                put(&mut step, again);
            }
            1 => {
                let count = self.maker.below(2);
                self.definitions(&mut step, count, &inside);
            }
            2 => {
                let count = 1 + self.maker.below(2);
                self.definitions(&mut step, count, &inside);
            }
            _ => {}
        }
        put(process, step);
        let place = place_of(number, at, size);
        self.show(&id, Figure::Shape(place), !name.is_empty());
        Step { id, at: place, may_have_condition: kind == 0 }
    }

    /// Puts `count` definitions in `event`, each of another kind.
    fn definitions(&mut self, event: &mut El, count: usize, scope: &[Bound]) {
        let holder = event.attr("id").unwrap().to_owned();
        let first = self.maker.below(DEFINITIONS.len());
        for (n, at) in (1..).zip(first..first + count) {
            let (word, kind) = DEFINITIONS[at % DEFINITIONS.len()];
            let mut definition = el(word, &[]);
            self.maker.dress(&mut definition, (&holder, Of::Definition { n, kind }), scope);
            put(event, definition);
        }
    }

    /// The flow `id` between the two steps `pair`.
    fn flow(&mut self, process: &mut El, id: &str, pair: &[Step], scope: &[Bound]) {
        let [from, to] = pair else { return };
        let name = self.maker.one(&NAMES);
        let mut flow = el("sequenceFlow", &[("id", id), ("sourceRef", &from.id), ("targetRef", &to.id)]);
        say(&mut flow, name);
        let inside = self.maker.dress(&mut flow, (id, Of::Element), scope);
        if from.may_have_condition && self.maker.chance(2) {
            let mut condition = el("conditionExpression", &[]);
            self.maker.dress(&mut condition, (id, Of::Condition), &inside);
            put(&mut flow, condition);
        }
        put(process, flow);
        let middle = |at: &[usize; 4]| at[1] + at[3] / 2;
        self.show(id, Figure::Edge([[from.at[0] + from.at[2], middle(&from.at)], [to.at[0], middle(&to.at)]]), !name.is_empty());
    }

    /// What no flow joins: a data object with its state, a text annotation and a group, each now and then. The group stands below everything.
    fn beside(&mut self, process: &mut El, number: usize, scope: &[Bound]) {
        let below = top(number) + 170;
        if self.maker.chance(2) {
            let (id, object) = (format!("Data{number}"), format!("Object{number}"));
            let mut behind = el("dataObject", &[("id", &object)]);
            self.maker.dress(&mut behind, (&id, Of::Behind), scope);
            let mut data = el("dataObjectReference", &[("id", &id), ("name", "Slip"), ("dataObjectRef", &object)]);
            let inside = self.maker.dress(&mut data, (&id, Of::Element), scope);
            let mut state = el("dataState", &[("name", "paid")]);
            self.maker.dress(&mut state, (&id, Of::State), &inside);
            put(&mut data, state);
            put(process, behind);
            put(process, data);
            self.show(&id, Figure::Shape([200, below, 36, 50]), true);
        }
        if self.maker.chance(2) {
            let id = format!("Note{number}");
            let mut note = el("textAnnotation", &[("id", &id)]);
            self.maker.dress(&mut note, (&id, Of::Element), scope);
            put(&mut note, El { children: vec![Node::Text("Look".to_owned())], ..el("text", &[]) });
            put(process, note);
            self.show(&id, Figure::Shape([600, below, 100, 40]), false);
        }
        if number == 1 && self.maker.chance(2) {
            let mut group = el("group", &[("id", "Round")]);
            self.maker.dress(&mut group, ("Round", Of::Element), scope);
            put(process, group);
            self.show("Round", Figure::Shape([FIRST, top(3), 200, 120]), false);
        }
    }

    fn show(&mut self, id: &str, figure: Figure, has_label: bool) {
        self.drawn.push(Drawn { id: id.to_owned(), figure, has_label });
    }

    /// The diagram of everything that was shown, on the plane of `shown`.
    fn diagram(&mut self, shown: &str, scope: &[Bound]) -> El {
        let mut diagram = el("pd:BPMNDiagram", &[("id", "Dia")]);
        let scope = self.maker.dress(&mut diagram, ("p1", Of::Diagram), scope);
        let mut plane = el("pd:BPMNPlane", &[("id", "Pla"), ("bpmnElement", shown)]);
        let scope = self.maker.dress(&mut plane, ("p1", Of::Plane), &scope);
        for drawn in std::mem::take(&mut self.drawn) {
            let word = if matches!(drawn.figure, Figure::Shape(_)) { "pd:BPMNShape" } else { "pd:BPMNEdge" };
            let mut figure = el(word, &[("id", &format!("{}_1", drawn.id)), ("bpmnElement", &drawn.id)]);
            if drawn.id.starts_with("Pool") || drawn.id.starts_with("Lane") {
                figure.set_attr("isHorizontal", "true");
            }
            let inside = self.maker.dress(&mut figure, (&drawn.id, Of::Shape), &scope);
            match drawn.figure {
                Figure::Shape([x, y, width, height]) => {
                    let mut bounds = el("pc:Bounds", &[]);
                    for (name, value) in [("x", x), ("y", y), ("width", width), ("height", height)] {
                        bounds.set_attr(name, &value.to_string());
                    }
                    put(&mut figure, bounds);
                }
                Figure::Edge(points) => {
                    for [x, y] in points {
                        put(&mut figure, el("pi:waypoint", &[("x", &x.to_string()), ("y", &y.to_string())]));
                    }
                }
            }
            if drawn.has_label {
                let mut label = el("pd:BPMNLabel", &[]);
                self.maker.dress(&mut label, (&drawn.id, Of::Label), &inside);
                put(&mut figure, label);
            }
            put(&mut plane, figure);
        }
        put(&mut diagram, plane);
        diagram
    }
}

/// The file of `seed`, and what its drawing keeps of it. One of four has no diagram.
pub(in crate::io::formats::bpmnfile) fn file(seed: u64) -> (El, Wanted) {
    let mut maker = Maker::new(seed);
    let has_diagram = !maker.chance(4);
    let mut model = Model { maker, has_diagram, drawn: Vec::new() };
    let root = model.root();
    (root, model.maker.finish())
}

fn el(name: &str, attributes: &[(&str, &str)]) -> El {
    El {
        name: name.to_owned(),
        attrs: attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect(),
        children: Vec::new(),
    }
}

fn put(into: &mut El, one: El) {
    into.children.push(Node::El(one));
}

/// Gives `el` the name `name`, and none when it is empty.
fn say(el: &mut El, name: &str) {
    if !name.is_empty() {
        el.set_attr("name", name);
    }
}

/// How far down the pool `number` begins, or the process that stands on the page.
fn top(number: usize) -> usize {
    FIRST + (number - 1) * NEXT_POOL
}

/// The box of the step `at` of the process `number`, in the middle of the upper half of its pool.
fn place_of(number: usize, at: usize, [width, height]: [usize; 2]) -> [usize; 4] {
    [200 + 160 * at, top(number) + 65 - height / 2, width, height]
}
