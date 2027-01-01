//! Where an upright letter stands across its column.

use diacraft_fonts::Face;

use crate::laid::Line;

/// The face's own share above and below the baseline where the face says none: the ideographic box most East Asian faces use.
const DEFAULT_ASCENT: f64 = 0.88;
const DEFAULT_DESCENT: f64 = 0.12;

/// What the upright letters of a column are centred on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Across {
    /// The middle of the column's box, at this place.
    Box(f64),
    /// The middle of the band that the letter's own face has round the baseline, which is at this place. A column taller than one height of the font has all
    /// the room beyond it over the letters, so that is not the middle of the box.
    Band(f64),
}

impl Across {
    /// That of the line `line` before it is turned, in a block that measures its lines by the font or by the size.
    pub(super) fn of(line: &Line, font_lines: bool) -> Across {
        if font_lines { Across::Band(line.baseline) } else { Across::Box((line.top + line.bottom) / 2.0) }
    }

    /// The middle of a letter whose own band has its middle `over` the baseline.
    pub(super) fn middle(self, over: f64) -> f64 {
        match self {
            Across::Box(middle) => middle,
            Across::Band(baseline) => baseline + over,
        }
    }
}

/// How far the middle of the band that `face` has round the baseline, from its ascent down to its descent, is over the baseline at `size`.
pub(crate) fn band_middle(face: &Face, size: f64) -> f64 {
    let (ascent, descent) = (face.ascent_share(), face.descent_share());
    let known = ascent.is_finite() && descent.is_finite() && ascent + descent > 0.0;
    let (ascent, descent) = if known { (ascent, descent) } else { (DEFAULT_ASCENT, DEFAULT_DESCENT) };
    (ascent - descent) / 2.0 * size
}
