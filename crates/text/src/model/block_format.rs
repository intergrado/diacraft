//! The cells of `Text Block Format`, and the block's height.

use crate::model::Rgba;

/// The cells of `Text Block Format`, and the block's height.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockFormat {
    pub left_margin: f64,
    pub right_margin: f64,
    pub top_margin: f64,
    pub bottom_margin: f64,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom, 3 and above top.
    pub vertical_align: u8,
    /// `TextDirection`: 1 sets text down the block, laid out by the `vertical` module; anything else is across.
    pub text_direction: u8,
    /// `DefaultTabStop`, paper inches: automatic tab stops lie at whole multiples of it from the text area's left edge (its right edge in a right-to-left
    /// paragraph).
    pub default_tab_stop: f64,
    /// `TextBkgnd` resolved (`None` for 0 and 255) and `TextBkgndTrans`.
    pub background: Option<(Rgba, f64)>,
    /// The block's height (`TxtHeight` on paper), which vertical alignment and the overflow flag need. `None` lays the text out
    /// in a block exactly as tall as it and its margins, so nothing overflows.
    pub height: Option<f64>,
    /// The words are drawn in the handwriting face, and small ones at 10 points (`hand-drawn.md`). For what is drawn, never for what a cell
    /// measures.
    pub handwritten: bool,
    /// The words stay whole: the lines break between words only, in a room as wide as the widest word needs, and a word longer than the block stands out of
    /// it (a project rule).
    pub whole_words: bool,
    /// The lines are measured by the height of the font: a `SpLine` below 0 is a multiple of the ascent and descent of the tallest faces on the line, as the
    /// faces the text is drawn with state them, and the baseline is where they have it. Without it a line is measured by the size of its letters, with
    /// the baseline three quarters down it. The space between two paragraphs is then the larger of the two they ask for, and without
    /// it their sum.
    pub font_lines: bool,
}

impl Default for BlockFormat {
    fn default() -> Self {
        BlockFormat {
            left_margin: 0.0,
            right_margin: 0.0,
            top_margin: 0.0,
            bottom_margin: 0.0,
            vertical_align: 1,
            text_direction: 0,
            default_tab_stop: 0.5,
            background: None,
            height: None,
            handwritten: false,
            whole_words: false,
            font_lines: false,
        }
    }
}
