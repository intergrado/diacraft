//! What a file holds before its references are followed: every element with the ids it names, borrowed from the XML tree.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use crate::kept::Kept;
use crate::model::{Condition, Direction, Expression, Kind, Leaves, Point, Role, Row, Task, Trigger};
use crate::notes::Notes;
use crate::write::model::{Look, RoleKind};

/// A reference as the file writes it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ref<'a> {
    /// The id it names in this file. `None` for one that names another file's element, and for a missing one.
    pub(crate) id: Option<&'a str>,
    /// What it names, for a front of the reader that looks its ids up itself, by the kind and the scope the file's format asks for. It wins over [`Raw::owners`].
    pub(crate) found: Option<Owner>,
    /// The attribute or the element that holds it.
    pub(crate) attribute: &'static str,
}

/// What the first element with an id is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    Node(usize),
    Flow(usize),
    Participant(usize),
    Lane(usize),
    Process(usize),
    CategoryValue(usize),
    GlobalTask(Task),
    /// An event definition at the root of the file.
    Definition(Trigger),
    /// A resource at the root of the file, at its place in the list.
    Resource(usize),
    /// A role of an activity, at its place in [`Raw::roles`].
    Role(usize),
    Choreography,
    Collaboration,
    /// A property, an input or an output of an activity or an event, which holds data and is no shape.
    Data,
    /// An element left out and counted already: a shape that names it is not told again.
    Dropped,
    /// No element: the point where the path of the connector ends, glued to nothing.
    Point,
    /// An element nothing is drawn for.
    Other,
}

/// Where in the model a node comes from, which says who may name it and when it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// An activity, an event or a gateway.
    Step,
    Boundary,
    DataObject,
    DataObjectReference,
    /// An input or an output of a process.
    ProcessData,
    DataStore,
    DataStoreReference,
    Message,
    Annotation,
    Group,
}

/// The sub-process and the process an element is in.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inside {
    pub(crate) process: Option<usize>,
    /// The sub-process, as a place in the list of nodes.
    pub(crate) parent: Option<usize>,
    /// How many sub-processes are round it.
    pub(crate) depth: usize,
}

#[derive(Debug)]
pub(crate) struct RawNode<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) text: Arc<str>,
    /// DiaCraft's own Shape Data of it.
    pub(crate) rows: Arc<[Row]>,
    pub(crate) kind: Kind,
    pub(crate) leaves: Leaves,
    pub(crate) origin: Origin,
    pub(crate) inside: Inside,
    /// The element it stands for, is attached to or calls.
    pub(crate) refers: Option<Ref<'a>>,
    /// The flow it takes when no other applies.
    pub(crate) default: Option<Ref<'a>>,
    pub(crate) event: Definitions<'a>,
    /// Whether the model itself says that a gateway shows its mark, whatever a diagram says.
    pub(crate) has_marker: bool,
    pub(crate) tags: Tags<'a>,
    /// Whether the front of the reader left it out, and has told of it where it is to be told of: a page DiaCraft lays out does not draw it, and it is not counted as missing.
    pub(crate) is_left_out: bool,
    /// The settings that other programs keep on it and on its parts, and the technical details of both, by their places in [`Raw::kept`].
    pub(crate) settings: Vec<usize>,
}

/// The categories and the roles of an element, as the file names them and as they are once every reference is followed.
#[derive(Debug, Default)]
pub(crate) struct Tags<'a> {
    pub(crate) category_refs: Vec<Ref<'a>>,
    /// The roles that go into a row of the drawing.
    pub(crate) role_refs: Vec<RawRole<'a>>,
    /// The labels of the category values, apart at semicolons.
    pub(crate) categories: Arc<str>,
    pub(crate) roles: Vec<Role>,
}

/// A role that an activity has, by the resource it names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RawRole<'a> {
    pub(crate) kind: RoleKind,
    pub(crate) reference: Ref<'a>,
}

/// A role that has an id, whether it goes into a row of the drawing or not: simulation data names it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NamedRole<'a> {
    /// The activity, by its place in the list of nodes.
    pub(crate) node: usize,
    /// The resource it refers to.
    pub(crate) reference: Option<Ref<'a>>,
}

/// A resource of the file.
#[derive(Debug)]
pub(crate) struct RawResource {
    pub(crate) id: Arc<str>,
    pub(crate) name: Arc<str>,
    pub(crate) is_entity: bool,
    /// As [`RawNode::settings`].
    pub(crate) settings: Vec<usize>,
}

/// The definitions of an event: the kinds of those it holds, the ones it names, and whether all of them have to happen.
#[derive(Debug, Default)]
pub(crate) struct Definitions<'a> {
    pub(crate) own: Vec<Trigger>,
    pub(crate) named: Vec<Ref<'a>>,
    pub(crate) is_parallel: bool,
}

#[derive(Debug)]
pub(crate) struct RawFlow<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) rows: Arc<[Row]>,
    pub(crate) sort: Sort,
    pub(crate) condition: Option<Expression>,
    pub(crate) sources: Vec<Ref<'a>>,
    pub(crate) target: Option<Ref<'a>>,
    /// The message that a message flow brings.
    pub(crate) message: Option<Ref<'a>>,
    pub(crate) inside: Inside,
    /// Whether the front of the reader left it out, as [`RawNode::is_left_out`].
    pub(crate) is_left_out: bool,
    pub(crate) tags: Tags<'a>,
    /// As [`RawNode::settings`].
    pub(crate) settings: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sort {
    /// What the flow itself says of when it is taken. Its source may name it as the usual one besides ([`RawNode::default`]).
    Sequence(Condition),
    Message,
    Association(Direction),
    /// Data that goes from its source to its target, each named by itself.
    Data,
    /// Data that goes into the activity or the event at this place in the list of nodes, and data that comes out of it.
    Input {
        owner: usize,
    },
    Output {
        owner: usize,
    },
}

#[derive(Debug)]
pub(crate) struct RawProcess<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    /// Whether `processType` says Public, or Private. `None` for a process that says neither.
    pub(crate) is_public: Option<bool>,
    /// The lanes of its first lane set that hold no others, in the order of the file.
    pub(crate) lanes: Vec<usize>,
    /// As [`RawNode::settings`], those of that lane set with them.
    pub(crate) settings: Vec<usize>,
}

#[derive(Debug)]
pub(crate) struct RawLane<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) rows: Arc<[Row]>,
    pub(crate) process: usize,
    pub(crate) members: Vec<Ref<'a>>,
    /// Whether the front of the reader left it out, as [`RawNode::is_left_out`].
    pub(crate) is_left_out: bool,
    /// As [`RawNode::settings`].
    pub(crate) settings: Vec<usize>,
}

#[derive(Debug)]
pub(crate) struct Participant<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) rows: Arc<[Row]>,
    pub(crate) process: Option<Ref<'a>>,
    pub(crate) many: bool,
    /// Whether its lanes stand side by side on a page DiaCraft lays out.
    pub(crate) is_vertical: bool,
    /// Whether it has no frame of its own: its process is drawn as one that no participant shows, and nothing is told of it.
    pub(crate) is_left_out: bool,
    /// As [`RawNode::settings`].
    pub(crate) settings: Vec<usize>,
}

/// A collaboration: what of the lists of participants and flows it holds.
#[derive(Debug)]
pub(crate) struct RawCollaboration<'a> {
    pub(crate) id: &'a str,
    pub(crate) documentation: Arc<str>,
    pub(crate) participants: Range<usize>,
    pub(crate) flows: Range<usize>,
    /// As [`RawNode::settings`].
    pub(crate) settings: Vec<usize>,
}

/// A box as the file writes it. A number that is none, or past the furthest coordinate, is `None`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RawBounds {
    pub(crate) x: Option<f64>,
    pub(crate) y: Option<f64>,
    pub(crate) width: Option<f64>,
    pub(crate) height: Option<f64>,
}

/// A valid box in units of the diagram, y down: its upper left corner, its width and its height, both above 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[derive(Debug)]
pub(crate) struct RawShape<'a> {
    pub(crate) id: &'a str,
    pub(crate) of: Option<Ref<'a>>,
    pub(crate) bounds: RawBounds,
    pub(crate) label: Option<Bounds>,
    /// The size of the text of its label, in units of the diagram, when the style of the label has a usable one.
    pub(crate) text_size: Option<f64>,
    pub(crate) is_expanded: bool,
    pub(crate) has_marker: bool,
    pub(crate) is_vertical: bool,
    /// The colors of the shape, and of its label.
    pub(crate) look: Look,
    /// As [`RawNode::settings`]: those of the shape and of its label.
    pub(crate) settings: Vec<usize>,
}

#[derive(Debug)]
pub(crate) struct RawEdge<'a> {
    pub(crate) id: &'a str,
    pub(crate) of: Option<Ref<'a>>,
    /// The shape or the edge it is drawn from and to, when the file says one.
    pub(crate) from: Option<Ref<'a>>,
    pub(crate) to: Option<Ref<'a>>,
    /// The waypoints that are points, in units of the diagram.
    pub(crate) points: Vec<Point>,
    /// Whether every waypoint was one.
    pub(crate) is_whole: bool,
    /// The envelope it asks for: whether its message starts the exchange.
    pub(crate) envelope: Option<bool>,
    pub(crate) label: Option<Bounds>,
    /// As [`RawShape::text_size`].
    pub(crate) text_size: Option<f64>,
    /// The text of an association, which has no name of its own in BPMN.
    pub(crate) name: Arc<str>,
    pub(crate) look: Look,
    /// As [`RawNode::settings`]: those of the edge and of its label.
    pub(crate) settings: Vec<usize>,
}

/// Where the places of a diagram come from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Source<'a> {
    /// The file's own numbers, with its `resolution`. What is wrong with them is told as they are drawn.
    Written(Option<&'a str>),
    /// Places the front of the reader worked out, with so many units to an inch. It has told what there is to tell of them.
    Worked(f64),
    /// Nowhere: DiaCraft lays the page out. The shapes of the diagram say only what is on it.
    #[default]
    Open,
}

#[derive(Debug, Default)]
pub(crate) struct RawDiagram<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) source: Source<'a>,
    /// Where DiaCraft's own page lies in the diagram, when the plane says so.
    pub(crate) page: Option<Bounds>,
    /// The notes of the diagram itself, which are those of the page of a sub-process.
    pub(crate) documentation: Arc<str>,
    pub(crate) plane: Option<Ref<'a>>,
    pub(crate) shapes: Vec<RawShape<'a>>,
    pub(crate) edges: Vec<RawEdge<'a>>,
    /// As [`RawNode::settings`]: those of the diagram and of its plane.
    pub(crate) settings: Vec<usize>,
}

/// What an element of a diagram with an id is: a shape or an edge of the diagram at the first place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drawn {
    Shape(usize, usize),
    Edge(usize, usize),
}

/// The format of a file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Format {
    #[default]
    Bpmn,
    Xpdl,
}

#[derive(Debug, Default)]
pub(crate) struct Raw<'a> {
    pub(crate) format: Format,
    /// The id of the root and the namespace that the file's own elements are named in, for a BPMN file.
    pub(crate) id: &'a str,
    pub(crate) namespace: &'a str,
    pub(crate) nodes: Vec<RawNode<'a>>,
    pub(crate) flows: Vec<RawFlow<'a>>,
    pub(crate) processes: Vec<RawProcess<'a>>,
    pub(crate) lanes: Vec<RawLane<'a>>,
    pub(crate) participants: Vec<Participant<'a>>,
    pub(crate) collaborations: Vec<RawCollaboration<'a>>,
    /// The labels of the category values.
    pub(crate) categories: Vec<Arc<str>>,
    /// The resources of the file, in its order.
    pub(crate) resources: Vec<RawResource>,
    /// The roles of the activities that have an id of their own.
    pub(crate) roles: Vec<NamedRole<'a>>,
    pub(crate) owners: HashMap<&'a str, Owner>,
    /// DiaCraft's own Shape Data of the page whose plane names the element with this id.
    pub(crate) page_rows: HashMap<&'a str, Arc<[Row]>>,
    pub(crate) diagrams: Vec<RawDiagram<'a>>,
    pub(crate) drawn: HashMap<&'a str, Drawn>,
    pub(crate) notes: Notes,
    /// What a BPMN file holds that is counted in silence ([`crate::model::Drawing`]).
    pub(crate) passed_over: u64,
    pub(crate) calls_elsewhere: u64,
    /// What other programs keep in a BPMN file, and its technical details.
    pub(crate) kept: Kept<'a>,
    /// Those of the root, by their places there.
    pub(crate) settings: Vec<usize>,
    /// Those of each global task and each category value, by its id: neither is a shape, and a call or a group stands for it.
    pub(crate) behind: HashMap<&'a str, usize>,
}

impl RawBounds {
    pub(crate) fn valid(&self) -> Option<Bounds> {
        let (x, y, width, height) = (self.x?, self.y?, self.width?, self.height?);
        (width > 0.0 && height > 0.0).then_some(Bounds { x, y, width, height })
    }

    pub(crate) fn corner(&self) -> Option<Point> {
        self.x.zip(self.y)
    }
}
