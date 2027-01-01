//! A sheet of paper with everything that stands on it: what the layout of a report gives, and what a writer draws.
//!
//! Every length is in inches. The origin of a sheet is its top left corner, `x` runs to the right and `y` runs down.

use diacraft_report::Anchor;
use diacraft_text::{Laid, Rgba};
use kurbo::{Point, Rect};

/// One finished sheet of paper.
#[derive(Clone, Debug)]
pub struct Sheet {
    /// The width of the paper.
    pub width: f64,
    /// The height of the paper: below the width when the sheet is turned on its side.
    pub height: f64,
    /// The number of the sheet, counted from 1.
    pub number: usize,
    /// What stands on the sheet, in the order it is drawn and read: what lies behind a text comes before it.
    pub items: Vec<Item>,
}

/// One thing on a sheet.
#[derive(Clone, Debug)]
pub enum Item {
    /// Lines of text.
    Text {
        /// The lines, in the frame of the layout: its `y` runs up. A text that goes on over sheets has an item with its own lines on each of them.
        laid: Laid,
        /// The characters that `chars` of a line and of a glyph count, in every item of the text. A line feed of the report is a line separator (U+2028) here.
        source: String,
        /// Where the origin of the layout's frame stands on the sheet: its point (x, y) is at (`at.x` + x, `at.y` - y).
        at: Point,
        /// What the text is to a screen reader.
        tag: Tag,
    },
    /// A filled rectangle.
    Fill {
        /// The rectangle.
        rect: Rect,
        /// Its colour.
        color: Rgba,
    },
    /// The outline of a rectangle.
    Stroke {
        /// The rectangle, whose edges are the middle of the line.
        rect: Rect,
        /// The colour of the line.
        color: Rgba,
        /// The width of the line.
        width: f64,
    },
    /// The place of a picture.
    Picture {
        /// The number the caller fills.
        slot: u32,
        /// Where the picture stands, in the proportions of the report's picture.
        rect: Rect,
        /// What the picture is to a screen reader.
        tag: Tag,
    },
    /// A place that is followed when it is clicked.
    Link {
        /// One rectangle for each line of the link on this sheet.
        rects: Vec<Rect>,
        /// Where it goes.
        to: LinkTo,
    },
    /// Where a link inside the report arrives.
    Destination {
        /// The name of the place.
        anchor: Anchor,
        /// The top of what the name stands for.
        y: f64,
    },
}

/// Where a link goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTo {
    /// A web, FTP or mail address that [`diacraft_report::Link::address`] let through.
    Address(String),
    /// A place in the report. `Plan::places` says where it is.
    Anchor(Anchor),
}

/// What an item is to a screen reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tag {
    /// The index of the block among the report's blocks. The lines of the front, which are no blocks, count on from the number of blocks: `Report::blocks().get(block)` gives none for
    /// them. Items with one number belong together, on however many sheets they stand. The line at the foot of a sheet belongs to none and has the largest number there is.
    pub block: usize,
    /// The part of the block.
    pub part: Part,
}

/// The part an item has in its block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The title of the report.
    Title,
    /// The line under the title.
    Subtitle,
    /// A heading of this level, 1 to 9. The heading of the contents is one of level 1.
    Heading(u8),
    /// A paragraph. A line under the title, such as the author, is one too, with its name and its value as two items.
    Paragraph,
    /// A quotation.
    Quote,
    /// Code.
    Code,
    /// The bullet or the number of a list item.
    ItemMark {
        /// The level of the list, counted from 0.
        level: u8,
        /// The number of the item in a numbered list; none for a bullet.
        number: Option<u32>,
    },
    /// The text of a list item. One whose block has no mark is a further paragraph of the item above.
    ItemBody {
        /// The level of the list, counted from 0.
        level: u8,
    },
    /// A cell that names its column or its row.
    Head {
        /// The row of the table, counted from 0. The header row, when there is one, is row 0.
        row: usize,
        /// The column, counted from 0.
        column: usize,
    },
    /// Any other cell of a table.
    Cell {
        /// The row of the table, counted from 0 as for a head.
        row: usize,
        /// The column, counted from 0.
        column: usize,
    },
    /// The text under a picture.
    Caption,
    /// A picture. The picture of the report holds its alternative text.
    Figure,
    /// An entry of the contents: its heading, then the number of the sheet.
    ContentsEntry,
    /// What a screen reader passes over: the line at the foot of a sheet, and a header row that is shown again.
    Decoration,
}
