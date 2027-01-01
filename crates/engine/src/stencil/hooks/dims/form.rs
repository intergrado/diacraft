//! What the stencil and the units of the page decide about a dimension (S-R12, S-R13): where its number stands, how its dimension line ends, and where its handles
//! stand after a drop. The sizes are the catalogue's. A master is built once for each kind of page, so each of the two holds its own form.

use crate::stencil::Units;
use crate::stencil::family_general::figure::{Facts, Path, f};

/// The turn that makes words level on the page on the shape that holds them: a mirrored shape turns what it holds the other way.
pub(in crate::stencil) const LEVEL_WORDS: &str = "IF(FlipX,Angle,-Angle)";

/// How far above its line the lower edge of a number stands, in inches: 2 pt.
const ABOVE: f64 = 2.0 / 72.0;

/// How far before the begin the number of an outside dimension ends, in inches: 12 pt.
const BEFORE_BEGIN: f64 = 12.0 / 72.0;

/// How high the block of a number is, in inches: a line of 8 pt.
const HIGH: f64 = 0.1334;

/// How long an arrowhead is and how far its wings stand from its line, in millimetres.
const ARROWHEAD: (f64, f64) = (2.0, 0.6);

/// How far a slanted stroke goes along and across its line on each side of it, in millimetres.
const SLANT: f64 = 1.0;

/// The handles on a US page (S-R13), by the ids of the masters within their stencil. The number of an outside dimension stands where the words of the drop put it.
static US_HANDLES: [Handles; 12] = [
    (&["horizontal", "vertical", "aligned-even"], &[(1.0, 0.25), (0.5, 0.25)]),
    (&["aligned-uneven"], &[(1.0, -0.25), (1.0, 0.25), (0.5, 0.25)]),
    (&["horizontal-outside", "vertical-outside", "aligned-out-even"], &[(0.5, 0.25), (-0.2825, 0.25)]),
    (&["aligned-out-uneven"], &[(0.5, -0.25), (0.5, 0.25), (-0.2825, 0.25)]),
    (&["horizontal-baseline", "vertical-baseline"], &[(0.5, 0.0), (0.5, 0.0), (0.5, 0.0), (1.0, 0.25), (0.0, 0.5)]),
    (&["ordinate-horizontal", "ordinate-vertical"], &[(0.5, 0.25), (0.5, 0.125)]),
    (&["ordinate-multi-horizontal", "ordinate-multi-vertical"], &[(0.5, 0.0), (0.5, 0.0), (0.5, 0.0), (1.0, 0.25)]),
    (&["radius", "radius-outside", "arc-radius", "diameter", "diameter-outside"], &[(0.25, 0.0)]),
    (&["angle-center"], &[(0.0, 1.0), (0.8642, 0.8642), (1.0, -0.0556)]),
    (&["angle-even"], &[(0.0, 1.0), (0.8642, 0.8642), (1.0, -0.0556), (0.25, -0.0556)]),
    (&["angle-uneven"], &[(0.0, 1.0), (0.9428, 0.9428), (1.1111, -0.0556)]),
    (&["angle-outside"], &[(0.0, 1.0), (-0.3845, 0.9938), (1.0, -0.0556)]),
];

/// How a dimension looks on its page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) struct Form {
    units: Units,
    architectural: bool,
}

/// Masters by their ids within their stencil, and where the handles of each stand after a drop, in inches on paper.
type Handles = (&'static [&'static str], &'static [(f64, f64)]);

impl Form {
    /// The form of the master `id` on a page of `units`.
    pub(in crate::stencil) fn of(id: &str, units: Units) -> Form {
        Form { units, architectural: id.starts_with("dimensioning-architectural.") }
    }

    /// Whether the numbers stand on their lines and level on the page: Engineering's on a US page. Every other one stands beside its line and is turned along it.
    pub(in crate::stencil) fn is_level(self) -> bool {
        self.units == Units::Us && !self.architectural
    }

    /// The end of the dimension line of a straight dimension at the place (`x`, `y`), whose arrowhead points along `way` (1 to the right, -1 to the left). Architectural's on a US page is one slanted
    /// stroke, and every other an open arrowhead. `mm` writes a length in millimetres as a formula.
    pub(in crate::stencil) fn line_end(self, [x, y]: [&str; 2], way: f64, mm: impl Fn(f64) -> String) -> Path {
        if self.units == Units::Us && self.architectural {
            let side = mm(SLANT);
            return Path::from(f(format!("{x}-{side}")), f(format!("{y}-{side}"))).line(f(format!("{x}+{side}")), f(format!("{y}+{side}"))).open();
        }
        let (long, wing) = (mm(ARROWHEAD.0), mm(ARROWHEAD.1));
        let back = || f(format!("{x}{}{long}", if way > 0.0 { "-" } else { "+" }));
        Path::from(back(), f(format!("{y}+{wing}"))).line(f(x), f(y)).line(back(), f(format!("{y}-{wing}"))).open()
    }

    /// `metric`, or `us` on a US page.
    pub(in crate::stencil) fn pick<T>(self, metric: T, us: T) -> T {
        if self.units == Units::Us { us } else { metric }
    }

    /// Where the handles of the dimension `short` (its id within its stencil) stand after a drop, in inches on paper: the US ones, or those that the spec records of the metric master. A figure
    /// that places one by a formula, as the one on the number of an angle or of an outside dimension, does so over this.
    pub(in crate::stencil) fn handles(self, short: &str, facts: &Facts) -> Vec<(f64, f64)> {
        let Some((_, us)) = US_HANDLES.iter().find(|(names, _)| self.units == Units::Us && names.contains(&short)) else {
            return facts.handles.iter().map(|handle| (handle.x, handle.y)).collect();
        };
        let mut places = us.to_vec();
        // The height of the line of Engineering's two upright ones is set at the begin, and of every other at the end.
        if !self.architectural
            && matches!(short, "vertical" | "vertical-outside")
            && let Some((along, _)) = places.first_mut()
        {
            *along = 0.0;
        }
        places
    }

    /// The size of the block of a length: as wide as its words, and at least as wide as those of the drop, by one line high. `length` writes a length in inches as a formula.
    pub(in crate::stencil) fn number_size(self, length: impl Fn(f64) -> String) -> [String; 2] {
        let least = match (self.units, self.architectural) {
            (Units::Metric, _) => 0.2934,
            (Units::Us, false) => 0.2319,
            (Units::Us, true) => 0.1297,
        };
        block_size(least, length)
    }

    /// How high in the block of the number of a line its pin is, which stands on the line: 2 pt under the block `high`, or its middle where the number stands on the line.
    pub(in crate::stencil) fn number_low(self, high: &str, length: impl Fn(f64) -> String) -> String {
        if self.is_level() { format!("{high}*0.5") } else { format!("-{}", length(ABOVE)) }
    }
}

/// The size of a block that is as wide as its words, `least` inches at least, and one line high.
pub(in crate::stencil) fn block_size(least: f64, length: impl Fn(f64) -> String) -> [String; 2] {
    [format!("MAX({},TEXTWIDTH(TheText))", length(least)), length(HIGH)]
}

/// How far from an end of the line the middle of an outside dimension's number stands: its block ends 12 pt before that end.
fn clear_of_an_end(length: impl Fn(f64) -> String) -> String {
    format!("(TxtWidth*0.5+{})", length(BEFORE_BEGIN))
}

/// The place along the line of the middle of an outside dimension's number: before the begin.
pub(in crate::stencil) fn before_the_begin(length: impl Fn(f64) -> String) -> String {
    format!("-{}", clear_of_an_end(length))
}

/// The same of a dimension that is mirrored when its end passes its begin: before the end that is the left one on the page then, or the lower one, and so past the end in the mirrored frame.
pub(in crate::stencil) fn before_the_left_end(length: impl Fn(f64) -> String) -> String {
    let clear = clear_of_an_end(length);
    format!("IF(FlipX,Width+{clear},-{clear})")
}
