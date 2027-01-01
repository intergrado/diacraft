//! Random files within the limits, made from a small language of actions, are written and read back as they went in.

use std::collections::HashMap;

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Condition, End, Form, Kind, LinkKind, Place as Read};
use diacraft_bpmn::notes::class;
use diacraft_bpmn::write::{Ids, model, write};
use diacraft_testkit_base::rng::SplitMix;

use super::make::{activity, common, edge, event, file, flow, lane_set, node, page, process, shape, text};
use super::model::{
    Collaboration, Expression, Gateway, Key, Lane, MessageFlow, Node, NodeKind, Participant, Plane, Position, Scope, SubProcess, Task, Trigger, Work,
};

/// How many files are made.
const CASES: u64 = 300;
/// How many of them are kept, when the variable names a folder.
const KEPT: u64 = 50;
/// The units in an inch of the pages made.
const UNITS: f64 = 96.0;

/// A process or a sub-process being made, with where it stands.
struct Held {
    page: u32,
    content: Scope,
    /// The pool of the process, by its place among the pools.
    pool: Option<usize>,
    /// The sub-process that holds it: the scope and the place of its node there.
    owner: Option<(usize, usize)>,
}

struct Pool {
    shape: u32,
    lanes: usize,
}

/// What one page is to be read back with.
#[derive(Default)]
struct Expected {
    nodes: Vec<(Key, Kind, Box4)>,
    links: Vec<Link>,
}

/// The file being made. Each scope but those of the processes is a sub-process, with a page of its own.
struct Maker {
    random: SplitMix,
    next: u32,
    scopes: Vec<Held>,
    pools: Vec<Pool>,
    messages: Vec<MessageFlow>,
    pages: Vec<Expected>,
}

/// Where the reader puts a point of a diagram: inches, y up, from the corner of the page that the file says.
struct Scale {
    left: f64,
    bottom: f64,
}

/// A box of a diagram: x, y, width and height, in units of the diagram, y down.
type Box4 = (f64, f64, f64, f64);

/// A link that a page is to be read back with: its key, its kind, the keys of its two ends and its points.
type Link = (Key, LinkKind, Key, Key, Vec<(f64, f64)>);

/// The frame of a pool that is drawn: the number of its shape, its box and the keys of its lanes.
type PoolFrame = (u32, Box4, Vec<Key>);

impl Maker {
    fn new(seed: u64) -> Maker {
        let outside = Held { page: 1, content: Scope::default(), pool: None, owner: None };
        Maker { random: SplitMix(seed), next: 1, scopes: vec![outside], pools: Vec::new(), messages: Vec::new(), pages: vec![Expected::default()] }
    }

    fn id(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    fn key(&mut self, page: u32) -> Key {
        Key::Shape { page, shape: self.id() }
    }

    fn add_pool(&mut self) {
        if self.pools.len() >= 4 {
            return;
        }
        let shape = self.id();
        let lanes = self.random.below(3);
        let at = self.pools.len();
        self.pools.push(Pool { shape, lanes });
        let mut content = Scope::default();
        if lanes > 0 {
            let lanes = (0..lanes).map(|_| Lane { common: common(self.key(1), "Lane"), members: Vec::new() }).collect();
            content.lanes = vec![lane_set("", lanes)];
        }
        self.scopes.push(Held { page: 1, content, pool: Some(at), owner: None });
    }

    /// The scopes a node may be added to: without pools the process outside them, and always the pools and the sub-processes.
    fn open(&self) -> Vec<usize> {
        let is_open = |at: &usize| *at > 0 || self.pools.is_empty() || self.scopes[0].content.nodes.len() < 3;
        (0..self.scopes.len()).filter(is_open).collect()
    }

    fn any_scope(&mut self) -> usize {
        let open = self.open();
        open[self.random.below(open.len())]
    }

    /// The box of the next node of the scope at `at`: in its lane when `lane` names one, else in its pool or below all pools.
    fn place(&mut self, at: usize, lane: usize, size: (f64, f64)) -> Box4 {
        let held = &self.scopes[at];
        let top = match held.pool {
            Some(pool) => 100.0 + 1000.0 * pool as f64 + 200.0 * lane as f64 + 20.0,
            None => 10_000.0 + 100.0 * held.owner.map_or(0, |_| at) as f64,
        };
        let count = self.pages[held.page as usize - 1].nodes.len();
        (100.0 + 120.0 * count as f64, top, size.0, size.1)
    }

    /// Adds a node of `kind` to the scope at `at`, in a lane of its pool when it has lanes. → its key.
    fn add(&mut self, at: usize, kind: NodeKind, read: Kind) -> Key {
        let page_number = self.scopes[at].page;
        let key = self.key(page_number);
        let pool = self.scopes[at].pool.filter(|_| self.scopes[at].owner.is_none());
        let lanes = pool.map_or(0, |pool| self.pools[pool].lanes);
        let lane = if lanes > 0 { self.random.below(lanes) } else { 0 };
        let place = self.place(at, lane, (80.0, 60.0));
        let mut made = node(0, "N", kind);
        made.common.key = key;
        let content = &mut self.scopes[at].content;
        content.nodes.push(made);
        if let Some(set) = content.lanes.first_mut() {
            set.lanes[lane].members.push(key);
        }
        self.pages[page_number as usize - 1].nodes.push((key, read, place));
        key
    }

    fn add_node(&mut self) {
        let at = self.any_scope();
        let (kind, read) = self.some_kind();
        self.add(at, kind, read);
    }

    fn some_kind(&mut self) -> (NodeKind, Kind) {
        match self.random.below(4) {
            0 => self.some_task(),
            1 => {
                let gateways = [Gateway::Exclusive, Gateway::Inclusive, Gateway::Parallel, Gateway::Complex, Gateway::EventBased];
                let gateway = gateways[self.random.below(gateways.len())];
                (NodeKind::Gateway(gateway), Kind::Gateway(gateway))
            }
            _ => self.some_event(),
        }
    }

    fn some_task(&mut self) -> (NodeKind, Kind) {
        let tasks = [Task::Plain, Task::User, Task::Service, Task::Send, Task::Receive, Task::Manual, Task::Script, Task::BusinessRule];
        let task = tasks[self.random.below(tasks.len())];
        let script = text(if task == Task::Script { "x = 1" } else { "" });
        let kind = activity(Work::Task { task, script: script.clone() });
        (kind, Kind::Activity { form: Form::Task { task, script }, repeats: super::model::Repeats::No, is_compensation: false })
    }

    fn some_event(&mut self) -> (NodeKind, Kind) {
        let events = [
            (Position::Start, Trigger::None),
            (Position::Start, Trigger::Timer),
            (Position::Intermediate, Trigger::Message),
            (Position::Intermediate, Trigger::Timer),
            (Position::IntermediateThrowing, Trigger::Message),
            (Position::End, Trigger::None),
            (Position::End, Trigger::Message),
        ];
        let (position, trigger) = events[self.random.below(events.len())];
        let triggers = if trigger == Trigger::None { Vec::new() } else { vec![trigger] };
        (event(position, &triggers), Kind::Event { position, trigger })
    }

    /// A sub-process with a page of its own, in a scope that is not too deep.
    fn add_page_inside(&mut self) {
        let at = self.any_scope();
        let depth = std::iter::successors(Some(at), |at| self.scopes[*at].owner.map(|owner| owner.0)).count();
        if depth > 3 || self.pages.len() >= 6 {
            return;
        }
        let kind = activity(Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content: Scope::default(), page_rows: Vec::new() });
        let read = Kind::Activity { form: Form::SubProcess, repeats: super::model::Repeats::No, is_compensation: false };
        self.add(at, kind, read);
        let owner = (at, self.scopes[at].content.nodes.len() - 1);
        self.pages.push(Expected::default());
        let page = u32::try_from(self.pages.len()).unwrap();
        self.scopes.push(Held { page, content: Scope::default(), pool: None, owner: Some(owner) });
    }

    /// The middle of the node of `key` on its page.
    fn middle(&self, page: u32, key: Key) -> (f64, f64) {
        let found = self.pages[page as usize - 1].nodes.iter().find(|(own, ..)| *own == key);
        let (_, _, (x, y, width, height)) = found.unwrap();
        (x + width / 2.0, y + height / 2.0)
    }

    /// A sequence flow between two nodes of one scope that may be joined: from no end event and to no start event.
    fn add_flow(&mut self) {
        let at = self.any_scope();
        let can = |node: &Node, position: Position| !matches!(&node.kind, NodeKind::Event { position: own, .. } if *own == position);
        let held = &self.scopes[at].content.nodes;
        let from: Vec<Key> = held.iter().filter(|node| can(node, Position::End)).map(|node| node.common.key).collect();
        let to: Vec<Key> = held.iter().filter(|node| can(node, Position::Start)).map(|node| node.common.key).collect();
        if from.is_empty() || to.is_empty() {
            return;
        }
        let source = from[self.random.below(from.len())];
        let target = to[self.random.below(to.len())];
        let page = self.scopes[at].page;
        let key = self.key(page);
        let mut made = flow(0, 0, 0);
        (made.common.key, made.source, made.target) = (key, source, target);
        let expression = self.random.below(3) == 0;
        made.condition = expression.then(Expression::default);
        let is_source = |node: &Node| node.common.key == source;
        let is_from_gateway = self.scopes[at].content.nodes.iter().any(|node| is_source(node) && matches!(node.kind, NodeKind::Gateway(_)));
        let points = vec![self.middle(page, source), self.middle(page, target)];
        self.scopes[at].content.flows.push(made);
        // A flow with a condition whose source is a gateway is read as a plain one, as BPMN draws it.
        let condition = if expression && !is_from_gateway { Condition::Expression } else { Condition::None };
        self.pages[page as usize - 1].links.push((key, LinkKind::Sequence(condition), source, target, points));
    }

    /// A message flow between two pools, from an activity, an event or the pool itself to one of the other.
    fn add_message(&mut self) {
        if self.pools.len() < 2 {
            return;
        }
        let one = self.random.below(self.pools.len());
        let other = (one + 1 + self.random.below(self.pools.len() - 1)) % self.pools.len();
        let (from, start) = self.end_of(one);
        let (to, end) = self.end_of(other);
        let key = self.key(1);
        self.messages.push(MessageFlow { common: common(key, "Msg"), source: from, target: to, message: None });
        self.pages[0].links.push((key, LinkKind::Message, from, to, vec![start, end]));
    }

    /// An end of a message flow in the pool at `at`: its activity or event, or the pool.
    fn end_of(&mut self, at: usize) -> (Key, (f64, f64)) {
        let held = self.scopes.iter().find(|held| held.pool == Some(at) && held.owner.is_none()).unwrap();
        let ends: Vec<Key> =
            held.content.nodes.iter().filter(|node| !matches!(node.kind, NodeKind::Gateway(_))).map(|node| node.common.key).collect();
        if ends.is_empty() || self.random.below(3) == 0 {
            let shape = self.pools[at].shape;
            return (Key::Shape { page: 1, shape }, (60.0, 100.0 + 1000.0 * at as f64));
        }
        let key = ends[self.random.below(ends.len())];
        (key, self.middle(1, key))
    }

    fn act(&mut self) {
        match self.random.below(7) {
            0 => self.add_pool(),
            1 | 2 => self.add_node(),
            3 | 4 => self.add_flow(),
            5 => self.add_message(),
            _ => self.add_page_inside(),
        }
    }

    /// The content of each sub-process goes into its node, the deepest first.
    fn fold(&mut self) {
        // A sub-process is made after what holds it, so from the last to the first.
        for held in (0..self.scopes.len()).rev() {
            let Some((at, node)) = self.scopes[held].owner else { continue };
            let inside = std::mem::take(&mut self.scopes[held].content);
            let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &mut self.scopes[at].content.nodes[node].kind else {
                panic!("the owner is a sub-process")
            };
            *content = inside;
        }
        self.scopes.retain(|held| held.owner.is_none());
    }

    /// The pool frame of the pool at `at`: the whole of its lanes, or one lane's room.
    fn frame(&self, at: usize) -> Box4 {
        let lanes = self.pools[at].lanes.max(1) as f64;
        (50.0, 100.0 + 1000.0 * at as f64, 8_000.0, 200.0 * lanes)
    }

    /// The pages of the sub-processes, the processes of the first page and every diagram.
    fn file(mut self) -> (model::File, Vec<Expected>, Vec<PoolFrame>) {
        let subs: Vec<(u32, Key)> =
            self.scopes.iter().filter_map(|held| held.owner.map(|(at, node)| (held.page, self.scopes[at].content.nodes[node].common.key))).collect();
        self.fold();
        let mut participants = Vec::new();
        let mut processes = Vec::new();
        let mut pools = Vec::new();
        for held in std::mem::take(&mut self.scopes) {
            let Some(at) = held.pool else {
                if !held.content.nodes.is_empty() || self.pools.is_empty() {
                    processes.push(process(Key::PageProcess(1), "Page-1", held.content));
                }
                continue;
            };
            let shape = self.pools[at].shape;
            let pool = Key::PoolProcess { page: 1, shape };
            let participant_key = Key::Shape { page: 1, shape };
            let lanes: Vec<Key> = held.content.lanes.iter().flat_map(|set| &set.lanes).map(|lane| lane.common.key).collect();
            let has_content = !held.content.nodes.is_empty() || !lanes.is_empty();
            participants.push(Participant { common: common(participant_key, "Pool"), process: has_content.then_some(pool), is_many: false });
            if has_content {
                processes.push(process(pool, "", held.content));
            }
            pools.push((shape, self.frame(at), lanes));
        }
        let messages = std::mem::take(&mut self.messages);
        let collaboration = (!participants.is_empty()).then(|| Collaboration {
            common: common(Key::Collaboration(1), ""),
            participants,
            flows: messages,
            artifacts: Vec::new(),
            page_rows: Vec::new(),
        });
        let plane = if collaboration.is_some() { Plane::Collaboration } else { Plane::Process };
        let mut pages = vec![page(1, plane, collaboration, processes)];
        for (number, activity) in subs {
            pages.push(page(number, Plane::Activity(activity), None, Vec::new()));
        }
        pages.sort_by_key(|page| page.page);
        let expected = std::mem::take(&mut self.pages);
        draw(&mut pages, &expected, &pools);
        (file(pages), expected, pools)
    }
}

impl Scale {
    fn of(page: &model::Page) -> Scale {
        let place = &page.diagram.page;
        Scale { left: place.x, bottom: place.y + place.height }
    }

    fn point(&self, (x, y): (f64, f64)) -> (f64, f64) {
        ((x - self.left) / UNITS, (self.bottom - y) / UNITS)
    }
}

/// The shapes and edges of the pages, at the places the expectations hold.
fn draw(pages: &mut [model::Page], expected: &[Expected], pools: &[PoolFrame]) {
    for (page, expected) in pages.iter_mut().zip(expected) {
        page.diagram.shapes = expected.nodes.iter().map(|(key, _, place)| shape(*key, *place)).collect();
        page.diagram.edges = expected.links.iter().map(|(key, _, _, _, points)| edge(*key, points)).collect();
    }
    let first = &mut pages[0].diagram;
    for (number, frame, lanes) in pools {
        first.shapes.push(shape(Key::Shape { page: 1, shape: *number }, *frame));
        for (row, lane) in lanes.iter().enumerate() {
            let height = 200.0;
            first.shapes.push(shape(*lane, (80.0, frame.1 + height * row as f64, frame.2 - 30.0, height)));
        }
    }
}

fn near(one: (f64, f64), other: (f64, f64)) -> bool {
    (one.0 - other.0).abs() < 1e-6 && (one.1 - other.1).abs() < 1e-6
}

/// Whether the place read is that of the box `(x, y, width, height)`.
fn is_at(place: Read, (x, y, width, height): Box4, scale: &Scale) -> bool {
    let Read::At(frame) = place else { return false };
    near(frame.centre, scale.point((x + width / 2.0, y + height / 2.0))) && near(frame.size, (width / UNITS, height / UNITS))
}

fn compare(seed: u64, written: &model::File, ids: &Ids, drawing: &Drawing, expected: &[Expected], pools: &[PoolFrame]) {
    let id = |key: Key| ids.id(key).unwrap().to_owned();
    assert_eq!(drawing.pages.len(), expected.len(), "{seed}: pages");
    for (number, (read, expected)) in drawing.pages.iter().zip(expected).enumerate() {
        let scale = Scale::of(&written.pages[number]);
        let mut by_id: HashMap<String, usize> = HashMap::new();
        for (at, node) in read.nodes.iter().enumerate() {
            by_id.insert(node.label.id.to_string(), at);
        }
        assert_eq!(read.nodes.len(), expected.nodes.len(), "{seed}: nodes of page {number}");
        for (key, kind, place) in &expected.nodes {
            let node = &read.nodes[by_id[&id(*key)]];
            assert_eq!(&node.kind, kind, "{seed}: {}", node.label.id);
            assert!(is_at(node.place, *place, &scale), "{seed}: {} is at {:?}, not {place:?}", node.label.id, node.place);
        }
        let end = |end: End| match end {
            End::Node(at) => read.nodes[at].label.id.to_string(),
            End::Pool(at) => read.pools[at].label.id.to_string(),
            other => format!("{other:?}"),
        };
        assert_eq!(read.links.len(), expected.links.len(), "{seed}: links of page {number}");
        for (key, kind, from, to, points) in &expected.links {
            let link = read.links.iter().find(|link| link.label.id.as_ref() == id(*key)).unwrap_or_else(|| panic!("{seed}: no link {}", id(*key)));
            assert_eq!((link.kind, end(link.from), end(link.to)), (*kind, id(*from), id(*to)), "{seed}: {}", id(*key));
            assert!(link.path.iter().zip(points).all(|(read, at)| near(*read, scale.point(*at))) && link.path.len() == points.len(), "{seed}: path");
        }
    }
    let first = &drawing.pages[0];
    assert_eq!(first.pools.len(), pools.len(), "{seed}: pools");
    let scale = Scale::of(&written.pages[0]);
    for (number, frame, lanes) in pools {
        let pool_id = id(Key::Shape { page: 1, shape: *number });
        let pool = first.pools.iter().find(|pool| pool.label.id.as_ref() == pool_id).unwrap_or_else(|| panic!("{seed}: no pool {pool_id}"));
        assert!(is_at(pool.place, *frame, &scale), "{seed}: {pool_id} is at {:?}", pool.place);
        let read: Vec<String> = pool.lanes.iter().map(|lane| lane.label.id.to_string()).filter(|id| !id.is_empty()).collect();
        assert_eq!(read, lanes.iter().map(|lane| id(*lane)).collect::<Vec<_>>(), "{seed}: lanes of {pool_id}");
    }
}

#[test]
fn a_file_made_of_actions_comes_back_as_it_went_in() {
    let keep = std::env::var_os("BPMN_KEEP_DIR");
    for seed in 0..CASES {
        let mut maker = Maker::new(seed);
        for _ in 0..maker.random.below(40) + 5 {
            maker.act();
        }
        let (written, expected, pools) = maker.file();
        let ids = Ids::of(&written);
        let whole = write(&written, &ids, None).unwrap_or_else(|refusal| panic!("{seed}: {refusal}"));
        if let Some(folder) = keep.as_ref().filter(|_| seed < KEPT) {
            std::fs::write(std::path::Path::new(folder).join(format!("there-and-back-{seed}.bpmn")), &whole.bytes).unwrap();
        }
        let drawing = diacraft_bpmn::read(&whole.bytes, 1 << 28).unwrap_or_else(|error| panic!("{seed}: {error}"));
        // The reader takes the file's units and passes over what is DiaCraft's own, which it cannot read yet.
        let told: Vec<&str> =
            drawing.notes.iter().map(|(class, _)| class).filter(|told| ![class::UNITS_USED, class::EXTENSION_IGNORED].contains(told)).collect();
        assert!(told.is_empty(), "{seed}: {told:?}\n{}", String::from_utf8_lossy(&whole.bytes));
        compare(seed, &written, &ids, &drawing, &expected, &pools);
    }
}
