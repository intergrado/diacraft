//! The lengths of a text that the Text dialog shows, each with the cell that holds it, and the unit each shows in (`docs/commands/shapes.md`; `docs/commands/format.md`).
//! The tab stops are not among them: their list is in the paper unit of the page.

use std::collections::BTreeMap;

use diacraft_units::Unit;

/// A length of a shape's text with a box of its own in the Text dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TextLength {
    Spacing,
    IndLeft,
    IndRight,
    IndFirst,
    SpaceBefore,
    SpaceAfter,
    LineHeight,
    BulletPoints,
    TextPosition,
    DefaultTab,
    MarginLeft,
    MarginRight,
    MarginTop,
    MarginBottom,
}

/// The units that lengths of a text show in, where the cells say one.
pub type TextUnits = BTreeMap<TextLength, Unit>;

impl TextLength {
    /// Every length.
    pub const ALL: [TextLength; 14] = [
        TextLength::Spacing,
        TextLength::IndLeft,
        TextLength::IndRight,
        TextLength::IndFirst,
        TextLength::SpaceBefore,
        TextLength::SpaceAfter,
        TextLength::LineHeight,
        TextLength::BulletPoints,
        TextLength::TextPosition,
        TextLength::DefaultTab,
        TextLength::MarginLeft,
        TextLength::MarginRight,
        TextLength::MarginTop,
        TextLength::MarginBottom,
    ];

    /// The margins, in the order of `TextSettings::margins`.
    pub const MARGINS: [TextLength; 4] = [TextLength::MarginLeft, TextLength::MarginRight, TextLength::MarginTop, TextLength::MarginBottom];

    /// The key `text.format` takes it by.
    pub fn key(self) -> &'static str {
        match self {
            TextLength::Spacing => "spacing",
            TextLength::IndLeft => "ind_left",
            TextLength::IndRight => "ind_right",
            TextLength::IndFirst => "ind_first",
            TextLength::SpaceBefore => "space_before",
            TextLength::SpaceAfter => "space_after",
            TextLength::LineHeight => "line_height",
            TextLength::BulletPoints => "bullet_points",
            TextLength::TextPosition => "text_position",
            TextLength::DefaultTab => "default_tab",
            TextLength::MarginLeft => "margin_left",
            TextLength::MarginRight => "margin_right",
            TextLength::MarginTop => "margin_top",
            TextLength::MarginBottom => "margin_bottom",
        }
    }

    /// The section its cell is in, `None` for a cell directly under the shape, and the name of the cell.
    pub(crate) fn cell(self) -> (Option<&'static str>, &'static str) {
        match self {
            TextLength::Spacing => (Some("Character"), "Letterspace"),
            TextLength::IndLeft => (Some("Paragraph"), "IndLeft"),
            TextLength::IndRight => (Some("Paragraph"), "IndRight"),
            TextLength::IndFirst => (Some("Paragraph"), "IndFirst"),
            TextLength::SpaceBefore => (Some("Paragraph"), "SpBefore"),
            TextLength::SpaceAfter => (Some("Paragraph"), "SpAfter"),
            TextLength::LineHeight => (Some("Paragraph"), "SpLine"),
            TextLength::BulletPoints => (Some("Paragraph"), "BulletFontSize"),
            TextLength::TextPosition => (Some("Paragraph"), "TextPosAfterBullet"),
            TextLength::DefaultTab => (None, "DefaultTabStop"),
            TextLength::MarginLeft => (None, "LeftMargin"),
            TextLength::MarginRight => (None, "RightMargin"),
            TextLength::MarginTop => (None, "TopMargin"),
            TextLength::MarginBottom => (None, "BottomMargin"),
        }
    }

    /// Whether `text.format` takes it in points, which it then shows in where its cell says no unit. The others are inches on the paper.
    pub fn is_in_points(self) -> bool {
        !matches!(self, TextLength::IndLeft | TextLength::IndRight | TextLength::IndFirst | TextLength::TextPosition | TextLength::DefaultTab)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/settings/text_length/tests.rs"]
mod tests;
