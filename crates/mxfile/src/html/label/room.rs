//! What the blocks round the words give their paragraphs (S-R62): the indents, the text indent, the line height and the mark of a list.

use crate::html::css::{BoxStyle, Length};

use super::el::El;
use super::line_height::LineHeight;

/// The farthest a sum of lengths goes, in px.
pub(super) const MOST_PX: f64 = 10_000.0;

/// The room a paragraph inside an element has.
#[derive(Debug, Clone, Copy)]
pub(super) struct Room {
    pub(super) left: f64,
    pub(super) right: f64,
    /// `text-indent`, which a block's blocks inherit.
    pub(super) first: f64,
    /// The size of the letters of the block the words are in.
    pub(super) size: f64,
    /// The line height of that block.
    pub(super) floor: f64,
    pub(super) line: LineHeight,
    /// Whether the mark of a list stands in the room of the words (`list-style-position:inside`).
    pub(super) inside: bool,
}

/// The space a block takes above and below its words: its `margin` and `padding`, each `(top, bottom)`.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Space {
    pub(super) margin: (f64, f64),
    pub(super) padding: (f64, f64),
}

impl Room {
    /// What a label starts with: letters of `size` px on lines 1.2 times as high.
    pub(super) fn root(size: f64) -> Room {
        Room { left: 0.0, right: 0.0, first: 0.0, size, floor: LineHeight::PLAIN.px(size), line: LineHeight::PLAIN, inside: false }
    }

    /// The room inside an inline element of letters of `own` px: its `line-height` is inherited, and nothing else of its box is read.
    pub(super) fn inline(self, style: &BoxStyle, own: f64) -> Room {
        let line = style.line.map_or(self.line, |value| LineHeight::of(value, own));
        Room { line, ..self }
    }

    /// The room inside the block `el` of letters of `own` px whose `style` says `style`, with the space it takes above and below. `level` is that of a heading, and `nested` is
    /// whether a list is in a list or a `dl` in a `dl`.
    pub(super) fn block(self, el: El, style: &BoxStyle, own: f64, (level, nested): (usize, bool)) -> (Room, Space) {
        let defaults = el.margins(level, own, nested);
        let of = |written: Option<Length>, default: f64| held(written.and_then(|l| l.px(own)).unwrap_or(default));
        let [top, right, bottom, left] =
            [0, 1, 2, 3].map(|side| of(style.margin.get(side).copied().flatten(), defaults.get(side).copied().unwrap_or(0.0)));
        let paddings = [0.0, 0.0, 0.0, el.padding_left()];
        let [pad_top, pad_right, pad_bottom, pad_left] =
            [0, 1, 2, 3].map(|side| of(style.padding.get(side).copied().flatten(), paddings.get(side).copied().unwrap_or(0.0)));
        let line = style.line.map_or(self.line, |value| LineHeight::of(value, own));
        let room = Room {
            left: held(self.left + left + pad_left),
            right: held(self.right + right + pad_right),
            first: style.indent.map_or(self.first, |indent| of(Some(indent), self.first)),
            size: own,
            floor: line.px(own),
            line,
            inside: style.list_inside.unwrap_or(self.inside),
        };
        (room, Space { margin: (top, bottom), padding: (pad_top, pad_bottom) })
    }
}

/// A length held to [`MOST_PX`] on either side; a number that is not finite is 0.
fn held(px: f64) -> f64 {
    if px.is_finite() { px.clamp(-MOST_PX, MOST_PX) } else { 0.0 }
}
