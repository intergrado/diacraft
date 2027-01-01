//! The format of a run, as the two writers take it.

use super::super::Rgb;
use super::super::settings::Position;

/// The format of a run, as the two writers take it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CharLook {
    /// The face's name as the document or the theme gives it; empty where there is none.
    pub(super) font: String,
    /// Points.
    pub(super) size: f64,
    pub(super) color: Rgb,
    pub(super) bold: bool,
    pub(super) italic: bool,
    /// The single line under the run; a double line is `double_underline`.
    pub(super) underline: bool,
    pub(super) double_underline: bool,
    /// The single line through the run; a double line is `double_strike`.
    pub(super) strike: bool,
    pub(super) double_strike: bool,
    /// Every letter a capital.
    pub(super) caps: bool,
    /// A lower-case letter drawn as a smaller capital.
    pub(super) small_caps: bool,
    /// The first letter of each word a capital.
    pub(super) initial_caps: bool,
    pub(super) position: Position,
}

impl Default for CharLook {
    fn default() -> CharLook {
        CharLook {
            font: String::new(),
            size: 12.0,
            color: Rgb(0, 0, 0),
            bold: false,
            italic: false,
            underline: false,
            double_underline: false,
            strike: false,
            double_strike: false,
            caps: false,
            small_caps: false,
            initial_caps: false,
            position: Position::Normal,
        }
    }
}
