//! The tables the reader and the writer share: font families, line ends and dash patterns.
use crate::head_size::{Drawn, HeadSize};

/// How far past its element's width the words of a label, and of a free text with a width of its own, may reach before they are broken. The
/// width of a scene's text element is that of its longest line in the source editor's own face, and a face that stands in for it can be wider: a letter
/// of Liberation Mono or Hack, which stand in for Comic Shanns, is 0.60 of the size wide and one of Comic Shanns 0.55, which is 1.1 times as wide.
macro_rules! stand_in_allowance {
    () => {
        1.15
    };
}

/// Every font family the source editor has a number for (4 is unused).
pub(crate) const FAMILIES: [Family; 9] = [
    Family { number: 1, name: "Virgil", line_height: 1.25 },
    Family { number: 2, name: "Helvetica", line_height: 1.15 },
    Family { number: 3, name: "Cascadia", line_height: 1.2 },
    Family { number: 5, name: "Excalifont", line_height: 1.25 },
    Family { number: 6, name: "Nunito", line_height: 1.25 },
    Family { number: 7, name: "Lilita One", line_height: 1.15 },
    Family { number: 8, name: "Comic Shanns", line_height: 1.25 },
    Family { number: 9, name: "Liberation Sans", line_height: 1.15 },
    Family { number: 10, name: "Assistant", line_height: 1.25 },
];

/// The family of a text whose face has none in [`FAMILIES`].
pub(crate) const OTHERWISE_FAMILY: &Family = &Family { number: 9, name: "Liberation Sans", line_height: 1.15 };

/// The line height of a text whose family has no number.
pub(crate) const OTHER_LINE_HEIGHT: f64 = 1.25;

/// The least and the largest `fontSize` that is read, px. A number outside such a range is read as the usual one.
pub(crate) const SIZES: [f64; 2] = [1., 10_000.];
pub(crate) const USUAL_SIZE: f64 = 20.;
/// The least and the largest `lineHeight`.
pub(crate) const LINE_HEIGHTS: [f64; 2] = [0.1, 10.];
/// The `TxtWidth` of a text that is never wrapped: as wide as its words, and no narrower than its shape.
pub const WIDTH_OF_THE_WORDS: &str = "MAX(Width,TEXTWIDTH(TheText))";

/// The `TxtWidth` of a text whose lines stand as the file has them: as wide as its words, no narrower than its shape, and no wider than
/// the allowance over it.
pub const WIDTH_OF_THE_WORDS_WITHIN: &str = concat!("MAX(Width,MIN(TEXTWIDTH(TheText),Width*", stand_in_allowance!(), "))");

/// The largest `strokeWidth`, px.
pub(crate) const WIDEST_STROKE: f64 = 10_000.;

/// The `strokeWidth`, px, from which a dashed or a dotted line takes the list of close dashes instead of the usual one. Found where the two lists are as near to
/// the runs, by the mean of |ln((a + 1) / (b + 1))| over marks and gaps in weights: 2 and 9 at 1.55 px, 3 and 10 at 1.40 px.
const CLOSE_DASHES_FROM_PX: f64 = 1.55;
const CLOSE_DOTS_FROM_PX: f64 = 1.40;

/// The values of a shape drawn by hand, written by the reader, which does not know the engine. The amount and the line's two
/// changes are chosen so that large boxes keep their corners nearly sharp and small shapes stay calm. The fill's change and the added weight are those
/// `shape.sketch` turns a sketch on with, and a test of the engine holds them together.
pub(crate) const SKETCH_AMOUNT: u32 = 8;
pub(crate) const SKETCH_LINE_CHANGE: f64 = 0.1;
pub(crate) const SKETCH_FILL_CHANGE: f64 = 0.2;
pub(crate) const SKETCH_LINE_WEIGHT: f64 = 0.;
pub(crate) const SKETCH_ROUGH_LINE_CHANGE: f64 = 0.175;
/// A `SketchSeed` is the element's `seed` modulo this.
pub(crate) const SKETCH_SEEDS: f64 = 65_536.;
/// The most points a sketch moves in one shape. A shape that needs more is drawn clean.
pub(crate) const SKETCH_MAX_POINTS: u64 = 2_800;

/// The sizes of the heads as the editor draws them (the length it gives them, a quarter of a piece for the diamonds and half for the others) and the size of
/// the drawing's mark in units of `S`: how far back an arrow and a triangle reach, how wide a circle is, and how high a bar and a crow's foot are.
const ARROW: HeadSize = HeadSize::new(25., 0.5, Drawn::Scaled(23.5), 1.);
const TRIANGLE: HeadSize = HeadSize::new(15., 0.5, Drawn::Scaled(14.), 2.);
const CIRCLE: HeadSize = HeadSize::new(15., 0.5, Drawn::Circle, 1.5);
const BAR: HeadSize = HeadSize::new(15., 0.5, Drawn::Scaled(30.), 1.5);
const DIAMOND: HeadSize = HeadSize::new(12., 0.25, Drawn::Scaled(24.), 4.5);
const ONE: HeadSize = HeadSize::new(20., 0.5, Drawn::Scaled(18.), 1.5);
const MANY: HeadSize = HeadSize::new(15., 0.5, Drawn::Scaled(14.), 1.5);
const ONE_OR_MANY: HeadSize = HeadSize::new(15., 0.5, Drawn::Scaled(18.), 1.5);

/// Every line end the source editor draws. Its bar is at the very end of the line, where the crossbar 24 sits 1.5 line weights back, and no solid long diamond is
/// among a drawing's line ends.
pub(crate) const HEADS: [Head; 14] = [
    head("arrow", None, 1, false, ARROW),
    head("bar", None, 24, true, BAR),
    head("cardinality_one", Some("crowfoot_one"), 24, false, ONE),
    head("circle", Some("dot"), 10, false, CIRCLE),
    head("circle_outline", None, 20, false, CIRCLE),
    head("triangle", None, 4, false, TRIANGLE),
    head("triangle_outline", None, 16, false, TRIANGLE),
    head("diamond_outline", None, 22, false, DIAMOND),
    head("diamond", None, 22, true, DIAMOND),
    head("cardinality_exactly_one", None, 25, false, ONE),
    head("cardinality_many", Some("crowfoot_many"), 27, false, MANY),
    head("cardinality_one_or_many", Some("crowfoot_one_or_many"), 28, false, ONE_OR_MANY),
    head("cardinality_zero_or_one", None, 30, false, ONE),
    head("cardinality_zero_or_many", None, 29, false, MANY),
];

/// The other line ends of a drawing that a kind of the editor's draws as it is, and the nearest kind for each of the rest.
const SAME_ENDS: [(u8, &str); 2] = [(42, "circle"), (41, "circle_outline")];

const NEAREST_ENDS: [(&[u8], &str); 7] = [
    (&[2, 5, 6, 8, 13, 39], "triangle"),
    (&[14, 15, 17, 18, 19, 40], "triangle_outline"),
    (&[11], "diamond"),
    (&[21, 34, 38], "diamond_outline"),
    (&[9, 23], "bar"),
    (&[26], "cardinality_exactly_one"),
    (&[31, 32, 33, 35, 36, 37], "cardinality_zero_or_one"),
];

/// A font family the source editor has a number for, and the line height, in font sizes, of a text in it that names none.
pub(crate) struct Family {
    pub number: u8,
    pub name: &'static str,
    pub line_height: f64,
}

/// A line end the source editor draws, and the line end of a drawing it opens as.
pub(crate) struct Head {
    pub name: &'static str,
    /// What files of before call it, where that is another name.
    pub older: Option<&'static str>,
    /// `BeginArrow` or `EndArrow`.
    pub end: u8,
    /// Whether that line end looks otherwise, which the import says. Such a row is not the one a drawing's line end is written by.
    pub nearest: bool,
    /// How big the editor draws it, for the size of that line end.
    pub size: HeadSize,
}

/// How a line is drawn: whole, in dashes or in dots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl Dash {
    pub(crate) const NAMES: [&str; 3] = ["solid", "dashed", "dotted"];
    /// The `strokeStyle` that says it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Dash::Solid => "solid",
            Dash::Dashed => "dashed",
            Dash::Dotted => "dotted",
        }
    }
    /// What a `strokeStyle` says; any other word is a whole line.
    pub(crate) fn called(name: &str) -> Dash {
        match name {
            "dashed" => Dash::Dashed,
            "dotted" => Dash::Dotted,
            _ => Dash::Solid,
        }
    }
    /// The `LinePattern` it opens as on a line of a `strokeWidth` of `stroke_px`: the editor's dashes have a fixed length in pixels, so a wider line takes a
    /// closer list.
    pub(crate) fn pattern(self, stroke_px: f64) -> f64 {
        match self {
            Dash::Solid => 1.,
            Dash::Dashed if stroke_px < CLOSE_DASHES_FROM_PX => 2.,
            Dash::Dashed => 9.,
            Dash::Dotted if stroke_px < CLOSE_DOTS_FROM_PX => 3.,
            Dash::Dotted => 10.,
        }
    }
    /// What draws the `LinePattern` `pattern` of a drawing, and whether that is only near it: a pattern that mixes dashes and dots, and a person's own.
    pub fn of_pattern(pattern: f64) -> (Dash, bool) {
        match pattern {
            1. => (Dash::Solid, false),
            p if [2., 7., 8., 9., 14., 15., 16., 21., 22., 23.].contains(&p) => (Dash::Dashed, false),
            p if [3., 10., 17.].contains(&p) => (Dash::Dotted, false),
            _ => (Dash::Dashed, true),
        }
    }
}

/// The family of the number `number`.
pub(crate) fn family(number: f64) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f64::from(f.number).to_bits() == number.to_bits())
}

/// The family called `name`.
pub(crate) fn family_called(name: &str) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f.name == name)
}

const fn head(name: &'static str, older: Option<&'static str>, end: u8, nearest: bool, size: HeadSize) -> Head {
    Head { name, older, end, nearest, size }
}

/// The line end called `name`, by the name of today or an older one.
pub(crate) fn head_called(name: &str) -> Option<&'static Head> {
    HEADS.iter().find(|h| h.name == name || h.older == Some(name))
}

/// What draws the line end `end` of a drawing, `None` for no line end at all, and whether it is only the nearest kind. A line end of a number this table does not
/// hold, or a person's own, is an `arrow`.
pub(crate) fn head_for(end: f64) -> (Option<&'static str>, bool) {
    if end == 0.0 {
        return (None, false);
    }
    let is = |n: &u8| f64::from(*n) == end;
    if let Some(exact) = HEADS.iter().find(|h| !h.nearest && is(&h.end)) {
        return (Some(exact.name), false);
    }
    if let Some((_, name)) = SAME_ENDS.iter().find(|(n, _)| is(n)) {
        return (Some(name), false);
    }
    let nearest = NEAREST_ENDS.iter().find(|(ends, _)| ends.iter().any(is));
    (Some(nearest.map_or("arrow", |(_, name)| name)), true)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/scenejson/src/tables/tests.rs"]
mod tests;
