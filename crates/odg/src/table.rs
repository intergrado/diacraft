//! The grid of an OpenDocument table, and the group of shapes that stands for the table in a drawing.
//!
//! A reader of the markup makes a [`Grid`] ([`PageTable`] says which object shape it stands for), and the group is made from it. The grid is in the table's own frame: lengths in inches,
//! columns from the left and rows from the top. The frame's size wins over the sizes the file states, so [`Tracks`] holds both.
//! [`group()`] makes the group.

pub mod counts;
pub mod edges;
pub mod edit;
pub mod fold;
pub mod group;
pub mod kept_tracks;
pub mod places;
pub mod tab_order;

pub use self::group::group;
pub use self::kept_tracks::stated_row_heights;
pub use crate::read::elements::table::sizes::{
    CellWidth, RowCell, column_stated, columns as column_widths, frame_that_fits, least_width, row_heights, row_heights_resized,
};

use std::sync::Arc;

use diacraft_doc::{Sheet, Text};

/// Most places (columns × rows) of one table drawn from its cells. A larger table stays the object of its frame.
pub const MAX_TABLE_CELLS: usize = 5_000;

/// Most places of all the tables of one drawing that are drawn from their cells, taken in document order. A table that would pass it stays the object of its frame, and does not count.
pub const MAX_DRAWING_TABLE_CELLS: usize = 20_000;

/// The grid of one table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid {
    /// The widths of the columns, from the left.
    pub columns: Tracks,
    /// The heights of the rows, from the top.
    pub rows: Tracks,
    /// The cells in the order of the table: row by row, and in a row from the left. A covered cell is no cell.
    pub cells: Vec<GridCell>,
    /// The lines, one pen for each different look.
    pub pens: Vec<Pen>,
    /// What the reader did not draw.
    pub left_out: LeftOut,
}

/// A table the reader found on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct PageTable {
    /// The `ID` of the page, a background page included.
    pub page: u32,
    /// The `ID` of the object shape that stands for the table's frame.
    pub shape: u32,
    pub grid: Grid,
}

/// The sizes of the columns, or of the rows, in inches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracks {
    /// The sizes the table is drawn with: scaled to the frame. Cells stand in shares of their sum.
    pub shown: Vec<f64>,
    /// The sizes as the file states them, which a writer needs when a row grew. As many as `shown`.
    pub stated: Vec<f64>,
    /// For each track that states no size in the file, its share of what the others leave of the frame, and `None` for one that states its size.
    pub open: Vec<Option<u32>>,
}

/// One cell: its place, its look and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct GridCell {
    /// The row of its top left place, from 0.
    pub row: u32,
    /// The column of its top left place, from 0.
    pub column: u32,
    /// The rows it covers, at least 1 and never past the last row.
    pub rows_spanned: u32,
    /// The columns it covers, at least 1 and never past the last column.
    pub columns_spanned: u32,
    /// `None` for no fill.
    pub fill: Option<Fill>,
    /// The paddings between the cell's box and its words.
    pub margins: Margins,
    pub vertical_align: VerticalAlign,
    pub words: Words,
}

/// A solid fill.
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    /// `#rrggbb`.
    pub colour: Arc<str>,
    /// 0 for none, 1 for a clear fill.
    pub transparency: f64,
}

/// The paddings of a cell's words, in inches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

/// Where the words stand in the height of their cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalAlign {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// The words of a cell, in the types in which the reader gives a shape its words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    /// `None` for a cell with no characters.
    pub text: Option<Arc<Text>>,
    /// The cells and rows the words need: the `Paragraph`, `Character` and `Field` sections, and text block cells such as `TextDirection`. The cell's own place, fill, margins and line are
    /// written over it.
    pub sheet: Sheet,
}

/// Lines of one look, and where they run.
#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    /// `#rrggbb`.
    pub colour: Arc<str>,
    /// The width as it is drawn, in inches.
    pub width: f64,
    pub dash: Dash,
    /// 0 for none, 1 for a clear line.
    pub transparency: f64,
    pub runs: Vec<Run>,
}

/// The dashes of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Dash {
    #[default]
    Solid,
    Dotted,
    Dashed,
    FineDashed,
    DashDot,
    DashDotDot,
}

/// A straight piece of line along one grid line, over whole tracks. A reader gives the runs of the lines that show: where two cells meet, only the one that wins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub axis: Axis,
    /// The grid line it runs along: 0 to the number of rows for [`Axis::Across`] (0 is the top edge), 0 to the number of columns for [`Axis::Down`] (0 is the left edge).
    pub edge: u32,
    /// The first track it runs beside, from 0: a column for [`Axis::Across`], a row for [`Axis::Down`].
    pub from: u32,
    /// One past the last track it runs beside.
    pub to: u32,
    /// How far off the grid line it lies, in inches: down for [`Axis::Across`], right for [`Axis::Down`]. 0 for a single line; the strokes of a double line lie on both sides.
    pub offset: f64,
}

/// The way a run goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    /// From left to right.
    Across,
    /// From the top downwards.
    Down,
}

/// What the reader did not draw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// Tables inside a cell. They stay in the file.
    pub tables_in_cells: u32,
    /// Shapes inside a cell. They stay in the file.
    pub shapes_in_cells: u32,
}
