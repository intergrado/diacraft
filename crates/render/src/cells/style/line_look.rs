//! What the outline paints.

use diacraft_color::Rgba;

use crate::painting::line::dash_styles::DashStyle;

use super::GradientSpec;

/// What the outline paints.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LineLook {
    /// Paper inches.
    pub weight: f64,
    pub color: Rgba,
    pub pattern: i64,
    pub cap: u8,
    pub rounding: f64,
    pub begin_arrow: i64,
    pub end_arrow: i64,
    pub begin_size: i64,
    pub end_size: i64,
    /// Whether the line's jumps are gaps: the pieces they leave are one line, with its ends at its own begin and end.
    pub jump_gaps: bool,
    /// The name the pattern's `USE` holds when the pattern is a master (254 and `USE("Name")`): which master the line is drawn with (`custom_pattern.rs`).
    pub pattern_use: Option<std::sync::Arc<str>>,
    /// What a pattern's own size is taken times: the shape's `DropOnPageScale`, which keeps what a drop on a page of another scale made at its size on paper, and 1 where it holds none.
    pub pattern_factor: f64,
    /// The name each end's `USE` holds when the end is a master (254 and `USE("Name")`): which master the end is drawn from (`custom_end.rs`).
    pub begin_use: Option<std::sync::Arc<str>>,
    pub end_use: Option<std::sync::Arc<str>>,
    pub compound: u8,
    pub gradient: Option<GradientSpec>,
    /// DiaCraft's dash style the shape holds, drawn in place of the pattern's list while the pattern reads the style's stand-in (`dash_styles.rs`: the cells win).
    pub dash: Option<&'static DashStyle>,
    /// Whether a layer's colour paints the line: a line end with colours of its own then takes it too.
    pub layered: bool,
}

impl LineLook {
    /// Whether the line asks for a mark at either end; what its numbers draw, if anything, is `ends::plan`'s to say.
    pub(crate) fn has_ends(&self) -> bool {
        self.begin_arrow != 0 || self.end_arrow != 0
    }
}
