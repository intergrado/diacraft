//! The line height that the elements round the words give (S-R62).

use crate::html::css::{LineValue, Unit};

use super::room::MOST_PX;

/// The line height as it is inherited: a share of the size of each run, or a length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum LineHeight {
    Share(f64),
    Px(f64),
}

impl LineHeight {
    /// What a label starts with: 1.2.
    pub(super) const PLAIN: LineHeight = LineHeight::Share(1.2);

    /// What a `line-height` of an element of `own_px` gives: a share stays a share, and `%`, `em` and lengths are those of the element's own size.
    pub(super) fn of(value: LineValue, own_px: f64) -> LineHeight {
        let px = |px: f64| LineHeight::Px(px.clamp(0.0, MOST_PX));
        match value {
            // `normal` of Helvetica's stand-ins.
            LineValue::Normal => LineHeight::Share(1.15),
            LineValue::Number(share) => LineHeight::Share(share),
            LineValue::Length(length) if length.unit == Unit::Percent => px(own_px * length.value / 100.0),
            LineValue::Length(length) => px(length.px(own_px).unwrap_or(0.0)),
        }
    }

    /// The height of a line of letters of `size_px`, at most [`MOST_PX`].
    pub(super) fn px(self, size_px: f64) -> f64 {
        let px = match self {
            LineHeight::Share(share) => share * size_px,
            LineHeight::Px(px) => px,
        };
        if px.is_finite() { px.clamp(0.0, MOST_PX) } else { MOST_PX }
    }
}
