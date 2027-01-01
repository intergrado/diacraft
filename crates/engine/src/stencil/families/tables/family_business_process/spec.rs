//! How one master of the Business Process stencils is written down for the finisher: the fields of its spec that the generic build does not act on (the text block, alignment and margins of M6,
//! the handles of M8, the hidden data rows of M10, the ends of a slanted line of M5) and what draws it besides its outline ([`Draw`]).

/// The most rows or columns a matrix of the House of Quality holds, and the upper end of its menu's steps: its largest side over its smallest cell (`User.wMax` 100 mm over 2.5 mm).
pub(super) const MAX_CELLS: u16 = 40;

/// Where a master's text stands (M6).
#[derive(Clone, Copy, Debug)]
pub(super) enum Block {
    /// The whole box, or the part the outline names.
    Outline,
    /// A block of shares of the box `w` by `h`, its local pin at `loc` (shares of the block) standing at the shares `x`, `y` of the box.
    Share { w: f64, h: f64, x: f64, y: f64, loc: (f64, f64) },
    /// A block of a line, `w` by `h` inches, its local pin at `loc` (shares of the block) standing at the share `x` of the line's length and `y` inches across it.
    Line { w: f64, h: f64, x: f64, y: f64, loc: (f64, f64) },
}

/// One control handle (M8): its row, its place (shares of the box; `y` in inches for a line's handle that the spec gives in inches), its behaviour codes, whether it glues, and its tip.
#[derive(Clone, Copy, Debug)]
pub(super) struct Handle {
    pub row: &'static str,
    pub x: f64,
    pub y: f64,
    pub y_inches: bool,
    pub xcon: u8,
    pub ycon: u8,
    pub glue: bool,
    pub tip: &'static str,
}

/// What draws a master besides the paths of its outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Draw {
    /// The outline alone.
    Outline,
    /// A rule across the box at the place of the first handle: level (`true`) or upright.
    Rule { level: bool },
    /// Two upright bars, at the place of the first handle from each end.
    Bars,
    /// A pictogram of [`super::pictures`], with the name below it.
    Picture(super::pictures::Picture),
    /// A matrix of the House of Quality ([`super::house`]).
    House(super::house::Part),
    /// The outline, and a word in a block beside the box on each side of it.
    SideWords,
}

/// The finisher's facts of one master.
#[derive(Clone, Copy, Debug)]
pub(super) struct Extra {
    pub identity: (u16, u16),
    /// `HorzAlign` and `VerticalAlign` (M6).
    pub align: (u8, u8),
    /// Left, right, top and bottom margins in points (M6).
    pub margins: [f64; 4],
    pub block: Block,
    pub handles: &'static [Handle],
    /// The Shape Data rows the shape keeps hidden (M10).
    pub hidden_data: &'static [&'static str],
    /// The span of a one-dimensional master's ends where it is no plain line to the right: across and up, in inches (M5).
    pub span: Option<(f64, f64)>,
    /// The angle the shape is turned on drop, in degrees, for a 2-D master the spec saw turned (M8).
    pub turned: f64,
    /// The angle the text block keeps on the page when the shape turns, in degrees, where it is not 0 (M6).
    pub text_angle: f64,
    pub draw: Draw,
    /// The words a picture's name member shows on drop.
    pub words: &'static str,
    /// The text size in points (M6), for the member that holds a picture's words.
    pub text_pt: f64,
}

impl Extra {
    pub(super) const NONE: Extra = Extra {
        identity: (0, 0),
        align: (1, 1),
        margins: [2.0; 4],
        block: Block::Outline,
        handles: &[],
        hidden_data: &[],
        span: None,
        turned: 0.0,
        text_angle: 0.0,
        draw: Draw::Outline,
        words: "",
        text_pt: 8.0,
    };
}
