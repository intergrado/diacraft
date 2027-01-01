//! The most a report may hold. Each bound keeps a writer, and the reader of its file, within reason.

/// The most blocks of a report: a drawing of many thousands of shapes, each with a few blocks, fits, and a hostile drawing cannot ask for an endless file.
pub const MAX_BLOCKS: usize = 200_000;

/// The most bytes of text in the blocks of a report: runs and their link addresses, captions and alternative texts. A writer keeps the text once and
/// writes it with escapes, up to six times as long.
pub const MAX_TEXT_BYTES: usize = 64 * 1024 * 1024;

/// The most table cells of a report: a browser or a word processor does not lay out more in a time a person waits for.
pub const MAX_CELLS: usize = 1_000_000;

/// The most columns of a table: the most a word processor's table takes.
pub const MAX_COLUMNS: usize = 63;

/// The most pictures of a report: each is asked for and written one at a time, and a report of more is no report.
pub const MAX_PICTURES: usize = 2_000;

/// The most bytes of an address a link holds: the longest a browser or a system opens without cutting.
pub const MAX_ADDRESS_BYTES: usize = 8_192;

/// The deepest heading level; the web page has six, and writes the deeper ones as the sixth.
pub const MAX_HEADING_LEVEL: u8 = 9;

/// The deepest list level, counted from 0: a list of more levels does not fit a page.
pub const MAX_LIST_LEVEL: u8 = 8;
