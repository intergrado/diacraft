//! What an XPDL file says of places, for each element the reader listed: the file's own numbers, and nothing worked out from them.

use std::sync::Arc;

use crate::model::Point;

/// What a file says of places. The lists that say so run beside those of [`Raw`](crate::raw::Raw): the first here is of the first there.
#[derive(Debug, Default)]
pub(crate) struct Given<'a> {
    /// `PixelsPerMillimeter` of the header's `LayoutInfo`.
    pub(crate) per_millimeter: Number,
    /// The pages the file lists, in its order.
    pub(crate) pages: Vec<GivenPage<'a>>,
    /// Beside [`Raw::participants`](crate::raw::Raw::participants), a pool each. One without a frame of its own is told by its `is_left_out` there.
    pub(crate) pools: Vec<GivenPool<'a>>,
    /// Every lane of the file in its order, with those that hold others and those of a pool without a frame.
    pub(crate) lanes: Vec<GivenLane<'a>>,
    /// Beside [`Raw::nodes`](crate::raw::Raw::nodes). The process of each is its `inside.process` there, and the activity a boundary event is on what its `refers` found.
    pub(crate) nodes: Vec<GivenNode<'a>>,
    /// Beside [`Raw::flows`](crate::raw::Raw::flows).
    pub(crate) flows: Vec<GivenFlow<'a>>,
    /// The sets of steps that blocks open.
    pub(crate) sets: Vec<GivenSet<'a>>,
}

/// A number of the file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Number {
    /// The file has none here.
    #[default]
    Missing,
    /// What stands here is no finite number.
    Unusable,
    Is(f64),
}

/// A `Page` of the file's `Pages`.
#[derive(Clone, Debug)]
pub(crate) struct GivenPage<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
}

#[derive(Debug)]
pub(crate) struct GivenPool<'a> {
    /// The process it shows, as its place in [`Raw::processes`](crate::raw::Raw::processes): of two pools that name one process the first alone has it.
    pub(crate) process: Option<usize>,
    pub(crate) is_vertical: bool,
    /// Its lanes in the order of the file, as places in [`Given::lanes`].
    pub(crate) lanes: Vec<usize>,
    pub(crate) entries: Vec<NodeEntry<'a>>,
}

#[derive(Debug)]
pub(crate) struct GivenLane<'a> {
    pub(crate) id: &'a str,
    /// The pool it stands in, as its place in [`Given::pools`].
    pub(crate) pool: usize,
    /// Its place in [`Raw::lanes`](crate::raw::Raw::lanes). `None` for a lane that holds others, which gives way to them.
    pub(crate) drawn: Option<usize>,
    pub(crate) entries: Vec<NodeEntry<'a>>,
}

#[derive(Debug, Default)]
pub(crate) struct GivenNode<'a> {
    /// The set it is in, as its place in [`Given::sets`]. `None` for what stands in a process or in the package itself.
    pub(crate) set: Option<usize>,
    /// The set a block opens.
    pub(crate) opens: Option<usize>,
    /// Whether its `View` asks for it to be drawn open: a block, or the call of a process.
    pub(crate) asks_open: bool,
    pub(crate) entries: Vec<NodeEntry<'a>>,
}

#[derive(Debug, Default)]
pub(crate) struct GivenFlow<'a> {
    /// The set it is in.
    pub(crate) set: Option<usize>,
    pub(crate) entries: Vec<FlowEntry<'a>>,
}

#[derive(Debug)]
pub(crate) struct GivenSet<'a> {
    pub(crate) id: &'a str,
    /// What is in it, as places in [`Raw::nodes`](crate::raw::Raw::nodes) in the order of the file.
    pub(crate) nodes: Vec<usize>,
}

/// One `NodeGraphicsInfo`: where one program put a pool, a lane or a shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NodeEntry<'a> {
    /// The program that wrote it, by its `ToolId`. `None` for an entry with none.
    pub(crate) tool: Option<&'a str>,
    /// Its `Coordinates`, when both are usable.
    pub(crate) point: Option<Point>,
    pub(crate) width: Number,
    pub(crate) height: Number,
    /// The page its `PageId` names, as its place in [`Given::pages`].
    pub(crate) page: Option<usize>,
    /// The older `Page` text.
    pub(crate) page_name: Option<&'a str>,
    /// The lane its `LaneId` names, as its place in [`Given::lanes`]: for a lane that holds others, the first inside it.
    pub(crate) lane: Option<usize>,
    pub(crate) is_visible: bool,
}

/// One `ConnectorGraphicsInfo`: the points one program gave a connector.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FlowEntry<'a> {
    /// The program that wrote it, by its `ToolId`. `None` for an entry with none.
    pub(crate) tool: Option<&'a str>,
    /// Its usable points, from where the flow starts to where it ends. An association that the file directs from its target is turned round, and so are its points.
    pub(crate) points: Vec<Point>,
    /// Whether every `Coordinates` of it was a usable point.
    pub(crate) is_whole: bool,
    /// The page its `PageId` names, as its place in [`Given::pages`].
    pub(crate) page: Option<usize>,
    /// The older `Page` text.
    pub(crate) page_name: Option<&'a str>,
    pub(crate) is_visible: bool,
}
