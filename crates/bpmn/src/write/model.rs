//! What a BPMN file is to hold, in plain values.
//!
//! A reference is a [`Key`] and never a text: only [`Ids`](super::Ids) makes the ids of a file. Each list stands in the drawing order of its page, back to front, and the pages in the order
//! of the tabs. A [`Text`] that is empty says that there is none.
//!
//! What holds the settings of another program has them in `settings`, each part with the word of the element it goes back on. Shapes
//! that hold the same share one [`Settings`], for an entry of a drawing may be large and be named by many. The technical details of the standard stand in the same parts, and the root elements
//! that they name in `roots`.

pub use crate::model::{Direction, Gateway, Of, Position, Repeats, Root, Settings, Task, Trigger};

use std::sync::Arc;

/// What an id is given to. `page` is the page's ID in the drawing and `shape` the shape's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Definitions,
    Collaboration(u32),
    Diagram(u32),
    /// The process of a page outside its pools.
    PageProcess(u32),
    /// The process of a pool, by its frame.
    PoolProcess {
        page: u32,
        shape: u32,
    },
    /// An element, a pool, a lane, a flow or a message, by its shape.
    Shape {
        page: u32,
        shape: u32,
    },
    /// The association that stands for the leader of a text annotation, by the annotation's shape.
    Leader {
        page: u32,
        shape: u32,
    },
    /// A resource of the drawing's list, by its number.
    Resource(u32),
    /// A resource that a row names and the list lacks, counted from 1.
    OtherResource(u32),
}

/// A whole file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct File {
    /// The drawing's title.
    pub name: Text,
    /// The version of the program that writes.
    pub version: Text,
    /// The `targetNamespace` that the drawing keeps from an opened file.
    pub namespace: Option<Text>,
    /// The ids the drawing keeps, in any order.
    pub kept: Vec<(Key, Text)>,
    pub resources: Vec<Resource>,
    /// The messages of all pages, each with a shape or an envelope.
    pub messages: Vec<Common>,
    pub pages: Vec<Page>,
    /// Those on the root.
    pub settings: Arc<Settings>,
    /// The root elements that the details lead to, at the places by which [`Settings::names`] names them. Only those that something in the
    /// file still leads to are written, and the document's.
    pub roots: Vec<Root>,
}

/// A page and its diagram. The page of a collapsed sub-process has no process of its own: what it holds stands in the [`Work::SubProcess`].
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// The page's ID in the drawing.
    pub page: u32,
    pub plane: Plane,
    pub collaboration: Option<Collaboration>,
    pub processes: Vec<Process>,
    pub diagram: Diagram,
    /// Those on the page's diagram, on its plane, on its collaboration, on its process outside the pools and on the first lane set of that.
    pub settings: Arc<Settings>,
}

/// What the plane of a page names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plane {
    /// The collaboration of the page.
    Collaboration,
    /// The process of the page outside its pools.
    Process,
    /// The sub-process whose page it is.
    Activity(Key),
}

/// What every element of the model has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Common {
    pub key: Key,
    /// Not written on a text annotation, a group, an association or a data association, which have no name in BPMN.
    pub name: Text,
    pub documentation: Text,
    /// Written on flow nodes, on sequence flows and on the references to data objects and data stores alone, for BPMN gives a category to nothing else.
    pub categories: Vec<Text>,
    pub rows: Vec<Row>,
    /// Those on the element, on what stands behind it or in it, and on its shape or edge. A participant has those on its process and on the first lane set of that too.
    pub settings: Arc<Settings>,
}

/// A row of Shape Data. What is `None` is not said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub name: Text,
    pub label: Option<Text>,
    pub kind: Option<Text>,
    pub value: Option<Text>,
    pub unit: Option<Text>,
    pub format: Option<Text>,
    pub prompt: Option<Text>,
    pub sort: Option<Text>,
    pub is_hidden: Option<bool>,
    pub asks: Option<bool>,
    pub calendar: Option<Text>,
    pub language: Option<Text>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub common: Common,
    /// `Public` or `Private`, when the drawing says one.
    pub is_public: Option<bool>,
    pub content: Scope,
    /// The page's own rows, when the plane names this process.
    pub page_rows: Vec<Row>,
}

/// What a process or a sub-process holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scope {
    pub lanes: Vec<LaneSet>,
    pub nodes: Vec<Node>,
    pub data: Vec<Data>,
    pub flows: Vec<Sequence>,
    pub artifacts: Vec<Artifact>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaneSet {
    pub name: Text,
    pub lanes: Vec<Lane>,
    /// Those on this lane set, when they are not told with what holds it.
    pub settings: Arc<Settings>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    pub common: Common,
    /// The flow nodes in it.
    pub members: Vec<Key>,
}

/// A flow node. Its `incoming` and `outgoing` are worked out from the sequence flows of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub common: Common,
    pub kind: NodeKind,
    /// Who does the work, on an activity.
    pub roles: Vec<Role>,
    /// The flow taken when no other is, on an activity and on an exclusive, inclusive or complex gateway.
    pub default: Option<Key>,
    /// The data that goes into an activity or a throwing event.
    pub inputs: Vec<DataFlow>,
    /// The data that comes out of an activity or a catching event.
    pub outputs: Vec<DataFlow>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Activity {
        work: Work,
        repeats: Repeats,
        is_compensation: bool,
    },
    Event {
        position: Position,
        /// The definitions of the event, in order. [`Trigger::None`], [`Trigger::Multiple`] and [`Trigger::ParallelMultiple`] are no definitions and are passed over.
        triggers: Vec<Trigger>,
        /// Whether all of them have to happen, on a catching event.
        is_parallel: bool,
        attached_to: Option<Key>,
    },
    Gateway(Gateway),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Work {
    Task {
        task: Task,
        script: Text,
    },
    SubProcess {
        sort: SubProcess,
        /// Whether an event starts it.
        is_triggered: bool,
        content: Scope,
        /// The rows of its own page.
        page_rows: Vec<Row>,
    },
    Call(Called),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubProcess {
    Plain,
    Transaction,
    AdHoc { in_sequence: bool },
}

/// What a call activity calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Called {
    Nothing,
    Process(Key),
    /// A global task with the activity's name, made for this call. A type that BPMN has no global task for gives a plain one.
    GlobalTask(Task),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Role {
    pub kind: RoleKind,
    pub resource: Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoleKind {
    Responsible,
    Accountable,
    Consulted,
    Informed,
    /// One that the simulation asks for.
    Simulation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    pub key: Key,
    pub name: Text,
    pub is_entity: bool,
    pub settings: Arc<Settings>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Data {
    pub common: Common,
    pub kind: DataKind,
}

/// `shared` is the word that the references to one data object of a process, or to one data store of the file, have in common.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataKind {
    Object {
        is_collection: bool,
        state: Text,
        shared: Option<Text>,
    },
    Store {
        shared: Option<Text>,
    },
    /// An input of a process.
    Input {
        is_collection: bool,
        state: Text,
    },
    /// An output of a process.
    Output {
        is_collection: bool,
        state: Text,
    },
}

/// A data association, held by the activity or the event it brings data into or out of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataFlow {
    pub common: Common,
    /// The data element at its other end.
    pub data: Key,
    /// Whether it is one of the two that stand for data joined to a sequence flow. Both have the key of the drawn line. The id of that key is what theirs and the edge's are
    /// made from, and no element has it.
    pub is_half: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequence {
    pub common: Common,
    pub source: Key,
    pub target: Key,
    pub condition: Option<Expression>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expression {
    pub text: Text,
    pub language: Text,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collaboration {
    pub common: Common,
    pub participants: Vec<Participant>,
    pub flows: Vec<MessageFlow>,
    pub artifacts: Vec<Artifact>,
    /// The page's own rows, when the plane names this collaboration.
    pub page_rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub common: Common,
    pub process: Option<Key>,
    pub is_many: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageFlow {
    pub common: Common,
    pub source: Key,
    pub target: Key,
    /// The message whose envelope the flow shows.
    pub message: Option<Key>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Artifact {
    Annotation {
        common: Common,
        text: Text,
    },
    Group {
        common: Common,
        value: Text,
    },
    /// The leader of an annotation is one too, with the key [`Key::Leader`].
    Association {
        common: Common,
        source: Key,
        target: Key,
        direction: Direction,
    },
}

/// Where a page shows what it holds, in units of the diagram, x to the right and y down.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagram {
    /// The page's name.
    pub name: Text,
    /// The page's description, on the page of a sub-process.
    pub documentation: Text,
    /// How many units an inch has.
    pub resolution: f64,
    /// The place of the page itself on the plane.
    pub page: Bounds,
    pub shapes: Vec<Shape>,
    pub edges: Vec<Edge>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub of: Key,
    pub bounds: Bounds,
    pub is_horizontal: Option<bool>,
    pub is_expanded: Option<bool>,
    pub has_marker: Option<bool>,
    /// A label, with its box when it has one.
    pub label: Option<Option<Bounds>>,
    pub look: Look,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    /// The flow it draws. For data joined to a sequence flow, the key of the two halves.
    pub key: Key,
    /// Whether it names the element of its key. An edge that stands for two halves names none.
    pub names_element: bool,
    pub points: Vec<(f64, f64)>,
    /// What it is drawn from and to, where that is not the model's own end.
    pub from: Option<Key>,
    pub to: Option<Key>,
    /// Whether the message of the envelope it shows starts the exchange.
    pub is_initiating: Option<bool>,
    /// The text of an association, which has no name in the model.
    pub name: Text,
    pub label: Option<Option<Bounds>>,
    pub look: Look,
}

/// The colors that are not the plain ones, each as red, green and blue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub fill: Option<[u8; 3]>,
    pub line: Option<[u8; 3]>,
    /// The color of the label. Without a label it is not written.
    pub text: Option<[u8; 3]>,
}

/// A text of the drawing.
pub type Text = Arc<str>;
