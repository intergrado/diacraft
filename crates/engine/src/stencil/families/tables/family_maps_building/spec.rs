//! How a master of the Building Plan stencils is written down for the finisher: the fields of its spec that the generic build does not act on (the text block, alignment and margins of
//! M6, the handles of M8, the hidden Shape Data rows of M10, the flips its menu turns) and the look of a one-dimensional master.

use crate::stencil::{ConnectorLook, LineEnd, Route};

/// One control handle (M8): its row, its place (shares of the box; `y` in inches on the master's paper where the spec gives inches), its behaviour codes, whether it glues,
/// and its tip.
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

/// A master that sizes itself from its Shape Data, with least sizes (item 7): the rows that set its width and its height, the size in drawing units it stands for
/// (millimetres, the rows' defaults) and the least size it keeps (millimetres).
#[derive(Clone, Copy, Debug)]
pub(super) struct Sized {
    pub width_row: &'static str,
    pub height_row: Option<&'static str>,
    pub size_mm: (f64, f64),
    pub least_mm: (f64, f64),
    /// The size of the US variant, in inches of drawing units, where the spec records one.
    pub us_in: Option<(f64, f64)>,
    /// The least size holds the Shape Data, and the factor of the drop scale scales the side after it, so a page without a scale takes the size on paper. Else the least size is the
    /// least a page shows.
    pub least_on_data: bool,
}

/// The finisher's facts of one master.
#[derive(Clone, Copy, Debug)]
pub(super) struct Extra {
    pub identity: (u16, u16),
    /// `HorzAlign` and `VerticalAlign` (M6).
    pub align: (u8, u8),
    /// Left, right, top and bottom margins in points (M6).
    pub margins: [f64; 4],
    /// The text block (M6): its pin's place and its width and height, as shares of the box.
    pub block: Option<[f64; 4]>,
    pub handles: &'static [Handle],
    /// The Shape Data rows the shape keeps hidden (M10).
    pub hidden_data: &'static [&'static str],
    /// The `User` cell a menu item turns over to mirror the drawing across, left to right (`FlipX`) and top to bottom (`FlipY`).
    pub flip_x: Option<&'static str>,
    pub flip_y: Option<&'static str>,
    pub sized: Option<Sized>,
    /// An evidence marker that measures its place from a reference point with its first handle.
    pub measure: bool,
}

/// The look of a one-dimensional master that draws its own figure along its line: no ends, the pattern and weight its spec gives (M13).
pub(super) const fn line_look(pattern: u8, weight_pt: f64) -> ConnectorLook {
    ConnectorLook {
        begin: LineEnd::None,
        end: LineEnd::None,
        pattern,
        guard_pattern: false,
        route: Route::Page,
        weight_pt: Some(weight_pt),
        compound: None,
    }
}
