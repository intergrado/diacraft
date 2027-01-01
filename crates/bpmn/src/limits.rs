//! The limits of a read, each inside the range the specification gives it. The writer holds to the same ones.
//!
//! A file past a limit is refused in words that name the limit, unless the row says that something is cut or left out and counted. No limit is a time.

/// Most bytes of a file, checked before it is read whole.
pub const MAX_FILE_BYTES: usize = 16 << 20;

/// Most levels of XML elements, the root's own counted.
pub(crate) const MAX_XML_DEPTH: usize = 128;

/// Most items of the XML tree: elements, attributes, runs of text and the rest.
pub(crate) const MAX_XML_ITEMS: usize = 1_000_000;

/// Most bytes of one attribute's value.
pub(crate) const MAX_ATTRIBUTE_BYTES: usize = 256 << 10;

/// Most `xmlns` declarations of one element, and of the whole file.
pub(crate) const MAX_DECLARATIONS_EACH: usize = 256;
pub(crate) const MAX_DECLARATIONS: usize = 65_536;

/// Most levels of sub-processes, one inside the next.
pub const MAX_SUB_PROCESS_DEPTH: usize = 32;

/// Most levels of lane sets, one inside the next.
pub(crate) const MAX_LANE_SET_DEPTH: usize = 16;

/// Most shapes drawn on all pages together. Pools, lanes and the envelopes of message flows are not counted.
pub const MAX_NODES: usize = 5_000;

/// Most connectors drawn on all pages together.
pub const MAX_LINKS: usize = 8_000;

/// Most lanes of one pool.
pub const MAX_LANES: usize = 128;

/// Most pools on all pages together.
pub const MAX_POOLS: usize = 256;

/// Most diagrams made into pages. The rest are left out and counted.
pub const MAX_PAGES: usize = 128;

/// Most waypoints of one edge. The path of an edge with more is left out and counted, and the edge is routed.
pub const MAX_WAYPOINTS_EACH: usize = 10_000;

/// Most waypoints of all edges.
pub(crate) const MAX_WAYPOINTS: usize = 200_000;

/// Most event definitions of one event, the ones it refers to counted.
pub(crate) const MAX_EVENT_DEFINITIONS: usize = 256;

/// Most characters of one text. A longer text is cut and counted. It is as long as a page's description may be.
pub const MAX_TEXT_CHARS: usize = 32_768;

/// Most bytes of all the lists of categories that a read makes by joining labels, one list for each element that is in several. Past it an element has its first label alone.
pub(crate) const MAX_JOINED_BYTES: usize = 8 << 20;

/// Most resources that one activity has in one role, as many names as its row takes. The rest are left out and counted. A shape of an activity copies its roles, one for each page that shows it.
pub(crate) const MAX_ROLES_EACH: usize = 32;

/// Most rows of Shape Data of one element, as many as `shapedata.define` takes and a shape holds: of a file to write, and of those that DiaCraft's own extension gives, where the rows
/// after them are passed over.
pub const MAX_ROWS_EACH: usize = 512;

/// Most such rows of a whole file. The rows after them are passed over.
pub(crate) const MAX_ROWS: usize = 200_000;

/// Furthest a coordinate is from 0, and the largest width or height, in units of the diagram.
pub const MAX_COORDINATE: f64 = MAX_UNITS as f64;

/// The same as a whole number, for the words that name it.
pub(crate) const MAX_UNITS: u32 = 1_000_000;

/// The least and the largest size of the font of a label that is taken, in units of the diagram.
pub(crate) const FONT_SIZES: std::ops::RangeInclusive<f64> = 1.0..=400.0;

/// The numbers.
pub const KEEP_LIMITS: KeepLimits =
    KeepLimits { bytes_each: 1 << 20, items_each: 50_000, depth: 64, bytes: 8 << 20, items: 250_000, entries: 20_000, written: 8 << 20 };

/// What an item of the XML tree and what is read of it take, in bytes.
pub(crate) const ITEM_BYTES: usize = 256;

/// Most processes of an XPDL file.
pub(crate) const MAX_PROCESSES: usize = 1_024;

/// Most sets of steps of an XPDL file, those of all its processes together.
pub(crate) const MAX_SETS: usize = 20_000;

/// Most steps, artifacts and data shapes read of an XPDL file, drawn or not.
pub(crate) const MAX_SHAPES_READ: usize = 20_000;

/// Most transitions, message flows and associations read of an XPDL file, drawn or not.
pub(crate) const MAX_FLOWS_READ: usize = 20_000;

/// The limits of the settings of other programs: of those read of a file, of those a drawing holds, and of those written into a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeepLimits {
    /// Most bytes of the names, the values and the texts of one setting.
    pub bytes_each: usize,
    /// Most elements, attributes, texts, comments and instructions of one setting.
    pub items_each: usize,
    /// Most elements of one setting that stand one inside the next, its own counted.
    pub depth: usize,
    /// Most bytes and items of all settings of a file, or of all entries of a drawing.
    pub bytes: usize,
    pub items: usize,
    /// Most entries of a drawing.
    pub entries: usize,
    /// Most bytes of all settings in a file that is written, as they are written.
    pub written: usize,
}
