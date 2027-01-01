//! What one `Character` row says that the window's Font group shows.

use super::super::Rgb;
use super::super::settings::Position;
use super::{Case, Mixed};

/// What one `Character` row says that the window's Font group shows.
pub(in crate::formatting) struct RunProps {
    pub(in crate::formatting) font: Option<String>,
    /// Points.
    pub(in crate::formatting) size: f64,
    /// The `Style` bit set: 1 bold, 2 italic, 4 underline.
    pub(in crate::formatting) style: u32,
    /// `Strikethru`, which a double line wins over ([`RunProps::single_strike`]).
    pub(in crate::formatting) strike: bool,
    /// `DblUnderline`.
    pub(in crate::formatting) double_underline: bool,
    /// `DoubleStrikethrough`.
    pub(in crate::formatting) double_strike: bool,
    pub(in crate::formatting) color: Rgb,
    pub(in crate::formatting) case: Case,
    pub(in crate::formatting) position: Position,
}

impl RunProps {
    /// Whether the run has the single line under it: bit 4 of `Style`, unless the line is double, which wins.
    pub(in crate::formatting) fn single_underline(&self) -> bool {
        self.style & 4 != 0 && !self.double_underline
    }

    /// Whether the run has the single line through it, as [`RunProps::single_underline`] for `Strikethru`.
    pub(in crate::formatting) fn single_strike(&self) -> bool {
        self.strike && !self.double_strike
    }

    /// Marks in `mixed` the properties in which `other` differs from this run. The face is compared in any case (matches faces so), the size to
    /// a millionth of a point (what the reply shows), the style bit by bit, so that two numbers that differ in another bit agree about this one, and a
    /// line by its kind, so that a single line beside a double one differs in both.
    pub(super) fn compare(&self, other: &RunProps, mixed: &mut Mixed) {
        mixed.font |= match (&self.font, &other.font) {
            (None, None) => false,
            (Some(a), Some(b)) => !a.eq_ignore_ascii_case(b),
            _ => true,
        };
        mixed.size |= (self.size * 1.0e6).round() != (other.size * 1.0e6).round();
        let differing = self.style ^ other.style;
        mixed.bold |= differing & 1 != 0;
        mixed.italic |= differing & 2 != 0;
        mixed.underline |= self.single_underline() != other.single_underline();
        mixed.double_underline |= self.double_underline != other.double_underline;
        mixed.strike |= self.single_strike() != other.single_strike();
        mixed.double_strike |= self.double_strike != other.double_strike;
        mixed.color |= self.color != other.color;
        mixed.case |= self.case != other.case;
        mixed.position |= self.position != other.position;
    }
}
