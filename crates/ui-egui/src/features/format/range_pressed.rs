//! How far a toggle of the characters or the paragraph is on over a range of a text.

use diacraft_engine::formatting::{Align, Case, Direction, Position, RangeLook};

use super::Pressed;
use crate::ribbon::spec::Press;

/// How far `press` is on over the characters a range shows: pressed or not when its runs agree, half pressed when they differ (a mixed toggle),
/// and for alignment the button of the paragraph's when the paragraphs agree and none when they differ. `None` for a press that is not of the
/// characters or the paragraph (the vertical alignment is the shape's, and is read from the shape).
pub(super) fn range_pressed(range: &RangeLook, press: Press) -> Option<Pressed> {
    let toggle = |mixed: bool, on: bool| {
        if mixed {
            Pressed::Part
        } else if on {
            Pressed::On
        } else {
            Pressed::Off
        }
    };
    let aligned = |to: Align| if !range.mixed.align && range.look.align == to { Pressed::On } else { Pressed::Off };
    match press {
        Press::Bold => Some(toggle(range.mixed.bold, range.look.bold)),
        Press::Italic => Some(toggle(range.mixed.italic, range.look.italic)),
        Press::Underline => Some(toggle(range.mixed.underline, range.look.underline)),
        Press::Strike => Some(toggle(range.mixed.strike, range.look.strike)),
        Press::DoubleUnderline => Some(toggle(range.mixed.double_underline, range.look.double_underline)),
        Press::DoubleStrike => Some(toggle(range.mixed.double_strike, range.look.double_strike)),
        Press::Subscript => Some(toggle(range.mixed.position, range.look.position == Position::Subscript)),
        Press::Superscript => Some(toggle(range.mixed.position, range.look.position == Position::Superscript)),
        Press::Left => Some(aligned(Align::Left)),
        Press::Center => Some(aligned(Align::Center)),
        Press::Right => Some(aligned(Align::Right)),
        Press::Justify => Some(aligned(Align::Justify)),
        Press::Distributed => Some(aligned(Align::Distributed)),
        Press::Bullets => Some(toggle(range.mixed.bullet, range.look.bullet != 0)),
        Press::Ltr => Some(toggle(range.mixed.direction, range.look.direction == Direction::LeftToRight)),
        Press::Rtl => Some(toggle(range.mixed.direction, range.look.direction == Direction::RightToLeft)),
        Press::AllCaps => Some(toggle(range.mixed.case, range.look.case == Case::AllCaps)),
        Press::SmallCaps => Some(toggle(range.mixed.case, range.look.case == Case::SmallCaps)),
        // The block's `TextDirection` is the shape's, whatever the characters selected.
        Press::None | Press::Top | Press::Middle | Press::Bottom | Press::Place(..) | Press::Vertical | Press::AutoSize | Press::Sketch => None,
    }
}
