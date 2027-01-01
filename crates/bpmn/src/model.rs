//! What a file says, in plain values: the pages it draws, what stands on each, and what could not be kept.

mod settings;

pub use crate::write::model::{Expression, Look, RoleKind, Row};
pub use settings::{
    DETAIL_EXTENSIONS, DetailForm, Measure, NamedRoot, Of, Part, Past, Root, RootRef, Settings, Single, Spaces, detail_forms, is_of_another_program,
    measure, same, singles, singles_within, strip_settings,
};
pub(crate) use settings::{Piece, measure_element, pieces};

use std::sync::Arc;

use crate::bpsim::Simulation;
use crate::notes::Notes;

/// What a file draws.
#[derive(Debug, Default, PartialEq)]
pub struct Drawing {
    pub pages: Vec<Page>,
    /// The id of the root of a BPMN file, empty when none is kept ([`PageIds`]).
    pub definitions_id: Arc<str>,
    /// The namespace a BPMN file names its own elements in, empty when it has none that a file DiaCraft writes can take.
    pub target_namespace: Arc<str>,
    /// The resources of a BPMN file, in its order, whether an activity uses one or not.
    pub resources: Vec<Resource>,
    /// What no shape shows on the root of a BPMN file.
    pub settings: Settings,
    /// The root elements of a BPMN file that no diagram shows and that are kept, in its order, each once.
    pub roots: Vec<Root>,
    pub notes: Notes,
    /// How many technical details of the standard stand on an element of a BPMN file that nothing drawn holds, a data store that nothing refers to among them. Nothing drawn is missing for
    /// them, so an open says nothing of them. They are for the question before such a file is replaced.
    pub passed_over: u64,
    /// How many of the technical details that a drawing holds from a BPMN file a file made of it says in its own way: the direction of a gateway, which follows its flows, and a name that
    /// the file gives twice. The question before such a file is replaced leaves them out.
    pub said_again: u64,
    /// The ids of every process, collaboration and participant of the file, whether or not a page shows it: by one of them a new file is known to be a later form of this one.
    pub model_ids: Vec<Arc<str>>,
    /// How many call activities name something to call that the file has neither as a process nor as a global task. It is in another file, or nowhere. An open says nothing of these either.
    pub calls_elsewhere: u64,
    /// The simulation data of a BPMN file, and what its names stand for.
    pub simulation: Simulation,
}

/// One page: what a diagram shows, or the whole model of a file that has no diagram.
#[derive(Debug, Default, PartialEq)]
pub struct Page {
    /// The diagram's own name, trimmed; empty when it has none.
    pub name: String,
    /// The page's width and height when the file places what is on it. `None` for a page DiaCraft lays out, and for one that draws nothing.
    pub size: Option<(f64, f64)>,
    /// Where the page's upper left corner is in the diagram of a BPMN file, in its units and y down. `None` where `size` is.
    pub origin: Option<Point>,
    /// The units in an inch of the diagram, when the file itself says them.
    pub resolution: Option<f64>,
    pub ids: PageIds,
    /// DiaCraft's own Shape Data of the page.
    pub rows: Arc<[Row]>,
    /// The notes of what the plane of the page names: a process, a collaboration, or the diagram of a sub-process's page.
    pub documentation: Arc<str>,
    /// The pools, the hindmost first.
    pub pools: Vec<Pool>,
    /// The shapes, the hindmost first.
    pub nodes: Vec<Node>,
    /// The connectors, the hindmost first.
    pub links: Vec<Link>,
    /// The groups of shapes a page without positions is laid out in, one under the next. Empty for a page the file places.
    pub areas: Vec<Area>,
    /// The element the diagram's plane names, by its number, when it is one of the file's flow elements: what a sub-process's own diagram shows.
    pub plane_element: Option<usize>,
    /// The processes whose elements the diagram's shapes name, by their numbers, in order, each once. What stands inside a sub-process is not counted. For a diagram without a shape, the
    /// process that its plane names.
    pub processes: Vec<usize>,
    /// The process of what stands in no pool, by its number, for a BPMN file.
    pub process: Option<usize>,
    /// What other programs keep on what the page stands for: its diagram and the plane of it, its collaboration, and the process of what stands in no pool with that one's lane set.
    pub settings: Settings,
}

/// The ids of what a page stands for and no shape of it shows. One is empty when the file has none, and when a BPMN file DiaCraft writes could not have it: an id that is no
/// name, and one that something before it holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageIds {
    pub diagram: Arc<str>,
    pub collaboration: Arc<str>,
    /// The process of what stands in no pool.
    pub process: Arc<str>,
}

/// What every element has: its id, its name, its notes, the text its shape shows and the Shape Data that DiaCraft's own extension gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    pub id: Arc<str>,
    pub name: Arc<str>,
    pub documentation: Arc<str>,
    pub text: Arc<str>,
    pub rows: Arc<[Row]>,
}

/// A box on the page: its middle, its width and its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub centre: Point,
    pub size: (f64, f64),
}

/// Where the file puts a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    At(Frame),
    /// The file's box is none: the shape has its usual size, with its upper left corner here.
    Corner(Point),
    /// The file has no positions.
    Open,
}

/// A resource of the file: a role or an entity that does work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    /// The id that the file gives it.
    pub id: Arc<str>,
    pub name: Arc<str>,
    pub is_entity: bool,
    pub settings: Settings,
}

/// A role of an activity, by the resource's place in [`Drawing::resources`]. The simulation's own roles are not among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role {
    pub kind: RoleKind,
    pub resource: usize,
}

/// A pool: a participant, or a process that has lanes and no participant.
#[derive(Debug, PartialEq)]
pub struct Pool {
    pub label: Label,
    /// The id of the pool's process, as [`PageIds`] has the page's.
    pub process: Arc<str>,
    /// The number of that process: it is the same on every page, whichever of them keeps the id.
    pub number: Option<usize>,
    /// Whether the participant stands for more than one.
    pub many: bool,
    /// Whether the lanes stand side by side.
    pub is_vertical: bool,
    pub place: Place,
    /// How wide the strip of the pool's name is, when the file leaves room for one before the lanes.
    pub strip: Option<f64>,
    /// The lanes from the top, or from the left. Never empty: a pool with no lanes of its own has one with no name.
    pub lanes: Vec<Lane>,
    /// The colors of the participant's shape.
    pub look: Look,
    /// As [`Node::text_size`].
    pub text_size: Option<f64>,
    /// The name of the pool's process, and whether it says Public or Private; empty and `None` for a pool without one.
    pub process_name: Arc<str>,
    pub is_public: Option<bool>,
    /// What other programs keep on the participant, on its shape, and on the pool's process with that one's lane set.
    pub settings: Settings,
}

#[derive(Debug, Default, PartialEq)]
pub struct Lane {
    pub label: Label,
    /// How thick the lane is, in inches. 0 when the file does not say.
    pub thickness: f64,
    pub look: Look,
    /// As [`Node::text_size`].
    pub text_size: Option<f64>,
    pub settings: Settings,
}

/// A shape.
#[derive(Debug, PartialEq)]
pub struct Node {
    pub label: Label,
    pub kind: Kind,
    pub leaves: Leaves,
    /// The definitions of an event that has several, in the order of the file.
    pub triggers: Vec<Trigger>,
    /// The id of the data object or the data store that the shape of a reference stands for. The shapes of one have it in common.
    pub object: Arc<str>,
    /// Whether a sub-process shows what is in it.
    pub is_expanded: bool,
    /// Whether an exclusive gateway shows its mark.
    pub has_marker: bool,
    pub place: Place,
    /// The activity a boundary event is attached to, as its place in the page's list of shapes, or the expanded sub-process that has the start or end event on its edge.
    pub attached: Option<usize>,
    /// The expanded sub-process that holds it in the model, as its place in the page's list of shapes, wherever the two are drawn. `None` for one that stands in none, and for one whose
    /// sub-process the page shows closed or not at all.
    pub inside: Option<usize>,
    /// The element's number in the file: the same element has the same number on every page.
    pub number: usize,
    /// The process a call activity calls, by its number, when it is one of the file's.
    pub calls: Option<usize>,
    pub look: Look,
    /// Where the file puts the box of the name, when it says.
    pub label_place: Option<Frame>,
    /// Whether the box of the name cannot be meant, so that the name stands where the shape has it.
    pub is_label_left: bool,
    /// The size of the text of the name, in inches, when the file says a usable one.
    pub text_size: Option<f64>,
    /// The labels of the categories the element is in, apart at semicolons; empty for none.
    pub categories: Arc<str>,
    /// Who works on an activity.
    pub roles: Vec<Role>,
    /// What other programs keep on the element, on what stands in it or behind it, and on its shape.
    pub settings: Settings,
}

/// What the element of a shape leaves open, so that DiaCraft's own row for it decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leaves {
    /// The element says all that a kind asks for.
    #[default]
    Nothing,
    /// A call activity that names nothing it calls: whether it is a task or a sub-process.
    Callee,
    /// An event of the flow that throws and has no definition: where it stands.
    Position,
    /// A catching event of the flow: whether it interrupts, which BPMN asks only of an event on an activity.
    Interruption,
    /// An ad hoc sub-process that an event starts: its boundary, for the kind of such a one says that it is ad hoc and no more.
    Boundary,
}

/// What a shape is, as the file says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Activity { form: Form, repeats: Repeats, is_compensation: bool },
    Event { position: Position, trigger: Trigger },
    Gateway(Gateway),
    Data { is_collection: bool, state: Arc<str>, role: DataRole },
    Store,
    Message,
    Annotation,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    Task {
        task: Task,
        script: Arc<str>,
    },
    SubProcess,
    EventSubProcess,
    Transaction,
    AdHoc {
        in_sequence: bool,
        besides: Besides,
    },
    /// A call of a global task, or of nothing.
    CallOfTask(Task),
    /// A call of a process, of this file or of another.
    CallOfProcess,
}

/// What an ad hoc sub-process is besides. A BPMN model has an element for each, so there it is nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Besides {
    Nothing,
    Event,
    Transaction,
}

/// The type of a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Plain,
    Service,
    Send,
    Receive,
    InstantiatingReceive,
    User,
    Manual,
    Script,
    BusinessRule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeats {
    No,
    Standard,
    Parallel,
    Sequential,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Start,
    StartNonInterrupting,
    Intermediate,
    IntermediateNonInterrupting,
    IntermediateThrowing,
    End,
}

/// What starts an event or comes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trigger {
    None,
    Message,
    Timer,
    Error,
    Escalation,
    Cancel,
    Compensation,
    Conditional,
    Link,
    Signal,
    Terminate,
    Multiple,
    ParallelMultiple,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gateway {
    Exclusive,
    Inclusive,
    Parallel,
    Complex,
    /// One that waits for one of several events.
    EventBased,
    /// The same at the start of a process.
    ExclusiveEventStart,
    ParallelEventStart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataRole {
    Plain,
    Input,
    Output,
}

/// A connector.
#[derive(Debug, PartialEq)]
pub struct Link {
    pub label: Label,
    /// The flow's number in the file: the same flow has the same number on every page. `None` for data on a sequence flow, which stands for more than one element.
    pub number: Option<usize>,
    pub kind: LinkKind,
    /// The condition of a sequence flow, whatever its kind shows of it. `None` when the file says nothing in it.
    pub condition: Option<Expression>,
    pub from: End,
    pub to: End,
    /// The points of its path, two or more, or none when DiaCraft routes it.
    pub path: Vec<Point>,
    /// The envelope that stands on the middle of a message flow.
    pub envelope: Option<Envelope>,
    pub look: Look,
    /// Where the file puts the box of the name, when it says.
    pub label_place: Option<Frame>,
    /// As [`Node::text_size`].
    pub text_size: Option<f64>,
    /// The labels of the categories of a sequence flow, apart at semicolons; empty for none.
    pub categories: Arc<str>,
    /// What other programs keep on the element, on its condition and on its edge.
    pub settings: Settings,
}

/// The envelope of a message flow: the message the flow brings, whose id, name and notes it has. They are empty for a flow that names no message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub label: Label,
    /// Whether the message starts the exchange, which a light envelope shows, or answers one.
    pub is_initiating: bool,
    /// What other programs keep on the message.
    pub settings: Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    Sequence(Condition),
    Message,
    Association(Direction),
    Data,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    None,
    Default,
    Expression,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    None,
    One,
    Both,
}

/// What an end of a connector is at, as a place in the page's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Node(usize),
    Pool(usize),
    Lane {
        pool: usize,
        lane: usize,
    },
    /// A connector without a point of its own, which holds no glue: the end stands at the middle of it, on a page without positions.
    Link(usize),
    /// The own point of a sequence flow or a message flow, half way along it, which holds glue.
    Flow(usize),
    /// Nothing that holds glue: the end stands where the connector's own path ends.
    Free,
}

/// The shapes of one process on a page without positions.
#[derive(Debug, Default, PartialEq)]
pub struct Area {
    /// The pool round them. Without one they are laid out as a graph.
    pub pool: Option<usize>,
    /// The flow nodes but the boundary events, in the order of the file.
    pub steps: Vec<Step>,
    /// Data and annotations: they stand under the lanes of a pool, and are laid out with the rest where there is none.
    pub loose: Vec<usize>,
}

/// A flow node in the grid of a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub node: usize,
    /// Its lane, from 0.
    pub lane: usize,
    /// The length of the longest chain of sequence flows to it.
    pub rank: usize,
}

/// A place or a length on the page, in inches, x to the right and y up.
pub type Point = (f64, f64);

impl Frame {
    pub fn left(&self) -> f64 {
        self.centre.0 - self.size.0 / 2.0
    }

    pub fn top(&self) -> f64 {
        self.centre.1 + self.size.1 / 2.0
    }
}
