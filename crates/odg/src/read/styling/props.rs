//! ODF formatting properties as cells: what each property gives, given what the chain of styles it is read through
//! resolves. Each property's value is read strictly (`units.rs`); a value the standard does not define is ignored and the attribute kept.
//!
//! A conversion has two inputs: a [`View`], the chains of styles in the order R3 walks them (a shape's paragraph style, then its graphic style, then
//! the default styles), and the set of properties that are the converted sheet's *own* (`own`): a style sheet's are those its style sets itself, and
//! a shape's are those of its automatic styles and those of the graphic chain its text link cannot reach. A cell is written when one of the
//! properties that feed it is own; its value is computed from what the view resolves, so a property that needs another to mean anything (a dash needs
//! the stroke width and the cap) reads the others along the same chain. A property the chain says nothing of takes the root's value.
mod hit;
mod line_fill_cells;
mod out;
mod padding;
mod said_cells;
mod turned;
mod view;

use diacraft_doc::Cell;
use diacraft_fonts::script::FontSlot;

use super::styles::{Kind, P, Tab};
use super::typed::{Marker, Name, Typed};
use crate::read::Reader;
use crate::read::values::cells;
use crate::read::values::units;
pub(crate) use hit::Hit;
pub(crate) use out::{CharacterInput, Out, bold, character, paragraph, right_to_left};
pub(crate) use padding::padding;
pub(crate) use said_cells::SaidCells;
pub(crate) use turned::{turn, turn_own};
pub(crate) use view::{Serves, View};

/// The marks and gaps of each `LinePattern` from 2 to 23, in weights, for a round or projecting cap.
pub(crate) const PATTERNS: [(u8, &[f64]); 22] = [
    (2, &[7.0, 5.0]),
    (3, &[0.0, 5.0]),
    (4, &[7.0, 5.0, 0.0, 5.0]),
    (5, &[7.0, 5.0, 0.0, 5.0, 0.0, 5.0]),
    (6, &[7.0, 5.0, 7.0, 5.0, 0.0, 5.0]),
    (7, &[19.0, 5.0, 7.0, 5.0]),
    (8, &[19.0, 5.0, 7.0, 5.0, 7.0, 5.0]),
    (9, &[3.0, 3.0]),
    (10, &[0.0, 3.0]),
    (11, &[3.0, 3.0, 0.0, 3.0]),
    (12, &[3.0, 3.0, 0.0, 3.0, 0.0, 3.0]),
    (13, &[3.0, 3.0, 3.0, 3.0, 0.0, 3.0]),
    (14, &[9.0, 3.0, 3.0, 3.0]),
    (15, &[9.0, 3.0, 3.0, 3.0, 3.0, 3.0]),
    (16, &[15.0, 9.0]),
    (17, &[0.0, 9.0]),
    (18, &[15.0, 9.0, 0.0, 9.0]),
    (19, &[15.0, 9.0, 0.0, 9.0, 0.0, 9.0]),
    (20, &[15.0, 9.0, 15.0, 9.0, 0.0, 9.0]),
    (21, &[39.0, 9.0, 15.0, 9.0]),
    (22, &[39.0, 9.0, 15.0, 9.0, 15.0, 9.0]),
    (23, &[1.0, 2.0]),
];

/// The prefix of DiaCraft's own dash names: the number of the pattern follows it.
pub(crate) const DASH_PREFIX: &str = "DiaCraft_20_dash_20_";

/// What follows the number in the name of a dash drawn for a flat cap.
pub(crate) const FLAT_SUFFIX: &str = "_20_flat";

/// The base of each size class, in points: the 0 to 5, and class 6 at the 18 points (DiaCraft's own rule).
pub(crate) const SIZE_BASES: [f64; 7] = [1.44, 1.8, 2.52, 3.24, 3.96, 9.0, 18.0];

/// The number of DiaCraft's filled diamond, the custom end of UML composition: its marker is `DiaCraft_20_end_20_254`, the one marker whose number is not in the table of line ends (the
/// cell it stands for is 254, the master).
pub(crate) const DIAMOND: u32 = 254;

/// How far a marker's width may be from a size class's, in points, for the class to be the marker's: over twice LibreOffice's largest rounding error
/// (0.046 pt) and under half the smallest gap between two classes of one number (0.54 pt).
pub(crate) const WIDTH_TOLERANCE: f64 = 0.1;

/// The prefix of DiaCraft's own marker names.
pub(crate) const MARKER_PREFIX: &str = "DiaCraft_20_end_20_";

/// The suffix that names a band class: `_20_t` and the class.
pub(crate) const BAND_SUFFIX: &str = "_20_t";

/// The width of a marker that states none, or a percentage, in inches (0.2 cm).
pub(crate) const NO_MARKER_WIDTH: f64 = 0.2 / 2.54;

/// The root's values a property the chain says nothing of takes: the cells DiaCraft's new drawing's
/// root holds, as numbers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Base {
    /// `Size` of the root's `Character` row 0, inches.
    pub size: f64,
    /// `LineWeight`, inches.
    pub weight: f64,
    /// `Style` of the root's `Character` row 0.
    pub style_bits: u32,
}

/// A name of DiaCraft's own marker: the number and the band class its suffix says (`None` for a name with no suffix).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OwnMarker {
    pub number: u32,
    pub band: Option<u32>,
}

/// Whether a conversion takes a property as its own.
pub(crate) type Own<'o> = &'o dyn Fn(Kind, P) -> bool;

/// The text-block cells of graphic properties: these follow a shape's text link in the model, not its line and fill links.
pub(crate) fn is_text_block(p: P) -> bool {
    matches!(p, P::TextareaVerticalAlign | P::Padding | P::PaddingTop | P::PaddingBottom | P::PaddingLeft | P::PaddingRight | P::WritingMode)
}

/// The fill, line and shadow cells.
pub(crate) fn line_fill(r: &mut Reader, view: &View<'_>, own: Own<'_>, base: &Base, out: &mut Out) {
    line_fill_cells::fill_cells(r, view, own, out);
    line_fill_cells::line_cells(r, view, own, base, out);
    line_fill_cells::shadow_cells(r, view, own, out);
}

/// `svg:stroke-linecap` as `LineCap`: `round` 0, `butt` 1, `square` 2.
fn cap_of(text: &str) -> Option<u8> {
    match text {
        "round" => Some(0),
        "butt" => Some(1),
        "square" => Some(2),
        _ => None,
    }
}

/// Whether the fill the view reads draws a ground under its marks: a hatch over its colour (`draw:fill-hatch-solid` true, the stand-in `FillPattern` of a hatch with a ground), through the style's
/// parents as the fill is read.
fn draws_ground(r: &mut Reader, view: &View<'_>) -> bool {
    let g = Kind::Graphic;
    view.value(r, g, P::Fill) == Some("hatch") && view.value(r, g, P::FillHatchSolid).and_then(units::boolean).unwrap_or(false)
}

/// `FillPattern` and the gradient cells from what the chain resolves `draw:fill` to.
fn fill_pattern(r: &mut Reader, view: &View<'_>, out: &mut Out) {
    let g = Kind::Graphic;
    match view.value(r, g, P::Fill) {
        Some("none") => out.direct.push(("FillPattern", cells::plain(0.0))),
        Some("solid") => {
            out.direct.push(("FillPattern", cells::plain(1.0)));
            out.direct.push(("FillGradientEnabled", cells::plain(0.0)));
        }
        Some("gradient") => {
            r.keep("gradient");
            let gradient = match view.typed(r, g, P::FillGradientName) {
                Some((Typed::Gradient(Name::Found(index)), _)) => view.set.gradient(*index),
                _ => None,
            };
            match gradient {
                Some(gradient) => {
                    // The stand-in, made when the definition was read (`gradient.rs`): the layout, the angle of a linear or axial one, and the stops.
                    out.direct.push(("FillPattern", cells::plain(1.0)));
                    out.direct.push(("FillGradientEnabled", cells::plain(1.0)));
                    out.direct.push(("FillGradientDir", cells::plain(f64::from(gradient.dir))));
                    if let Some(angle) = gradient.angle {
                        out.direct.push(("FillGradientAngle", cells::angle(angle)));
                    }
                    out.stops = Some(gradient.stops.iter().map(|(c, at)| (cells::text(&units::hex(*c)), cells::plain(*at))).collect());
                    out.stops_through = view.set.most_stop_rows();
                }
                None => {
                    r.warn("gradient_not_found", || "a fill names a gradient the drawing does not have; it fills solid".to_owned());
                    out.direct.push(("FillPattern", cells::plain(1.0)));
                    out.direct.push(("FillGradientEnabled", cells::plain(0.0)));
                }
            }
        }
        Some("hatch") => {
            r.keep("hatch");
            let solid = view.value(r, g, P::FillHatchSolid).and_then(units::boolean).unwrap_or(false);
            out.direct.push(("FillPattern", cells::plain(if solid { 1.0 } else { 0.0 })));
            // A hatch draws no gradient, whatever the style it takes after fills with.
            out.direct.push(("FillGradientEnabled", cells::plain(0.0)));
        }
        Some("bitmap") => {
            r.keep("bitmap_fill");
            out.direct.push(("FillPattern", cells::plain(0.0)));
        }
        Some(_) => r.keep("property_value"),
        None => {}
    }
}

/// The `LinePattern` of a `draw:stroke="dash"` ([`super::dash::DashRead`]). A dash that is no pattern of the table's is kept.
fn dash_pattern(r: &mut Reader, view: &View<'_>, base: &Base) -> u8 {
    let g = Kind::Graphic;
    let dash = match view.typed(r, g, P::StrokeDash) {
        Some((Typed::Dash(Name::Found(index)), _)) => view.set.dash(*index),
        _ => None,
    };
    let weight = view.length(r, g, P::StrokeWidth).map_or(base.weight, |l| l.inches);
    let capped = view.value(r, g, P::StrokeLinecap).is_some_and(is_capped);
    let read = super::dash::DashRead::of(dash, weight, capped);
    // The runs made are walked once each, and counted.
    r.path_units(read.runs);
    if read.stands_in {
        r.keep("dash");
    }
    read.pattern
}

/// Whether a `svg:stroke-linecap` adds to the marks of a dash: a round or a square one does, and a line that names no cap has a flat one.
pub(crate) fn is_capped(cap: &str) -> bool {
    cap_of(cap).is_some_and(|cap| cap != 1)
}

/// The pattern and cap form of DiaCraft's own dash of this name: `DiaCraft_20_dash_20_<n>` for 2 to 23, and `_20_flat` after it for the
/// form of a flat cap, the number written with no sign and no leading zero. `None` for any other name.
pub(crate) fn own_dash(name: &str) -> Option<(u8, bool)> {
    let rest = name.strip_prefix(DASH_PREFIX)?;
    let (digits, flat) = match rest.strip_suffix(FLAT_SUFFIX) {
        Some(digits) => (digits, true),
        None => (rest, false),
    };
    let n: u8 = digits.parse().ok()?;
    ((2..=23).contains(&n) && n.to_string() == digits).then_some((n, flat))
}

/// The spread of each line end across the line, in `S`: the where the table measures it, and the (DiaCraft's own rule) where it
/// does not: 8 and 19 take 4's box, 18 takes 6's, 31 to 37 are a disc and bars 1.5 across, 34 and 38 carry a long diamond 2.24 across, and 40, 44 and 45 are
/// heads and triangles 2 across. `None` for a number that is not 1 to 45.
pub(crate) fn spread(n: u32) -> Option<f64> {
    match n {
        1..=4 | 8 | 9 | 12..=17 | 19 | 23 | 39 | 40 | 43..=45 => Some(2.0),
        5 => Some(1.99),
        6 | 18 => Some(2.02),
        7 => Some(1.92),
        10 | 11 | 20 | 21 | 24..=33 | 35..=37 | 41 | 42 => Some(1.5),
        22 | 34 | 38 => Some(2.24),
        _ => None,
    }
}

/// The width of the filled diamond's marker at a size class of `base` points and a line of `weight_pt` points: ten times the height of the alignment box, which is the
/// weight times the unit at the class over the unit at Medium, both at that weight. 0 for a weight of 0: a box of no height draws nothing.
pub(crate) fn diamond_width(base: f64, weight_pt: f64) -> f64 {
    10.0 * weight_pt * (base + weight_pt) / (SIZE_BASES[2] + weight_pt)
}

/// The size class whose width for number `n` at line weight `weight_pt` is nearest `width_pt`, the smaller of two as near, and how far off it is;
/// `None` when the number has no spread, and for the filled diamond at a weight of 0.
pub(crate) fn nearest_class(n: u32, weight_pt: f64, width_pt: f64) -> Option<(usize, f64)> {
    // The filled diamond's width follows the weight in a way of its own; at a weight of 0 every class is as wide as another (none), so no class is read.
    let diamond = n == DIAMOND;
    if diamond && !(weight_pt.is_finite() && weight_pt > 0.0) {
        return None;
    }
    let spread = if diamond { 0.0 } else { spread(n)? };
    SIZE_BASES
        .iter()
        .enumerate()
        .map(|(class, base)| {
            let width = if diamond { diamond_width(*base, weight_pt) } else { spread * (base + weight_pt) };
            (class, (width - width_pt).abs())
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A whole number written with no sign and no leading zero, from `low` to `high`.
fn plain_number(digits: &str, low: u32, high: u32) -> Option<u32> {
    // Digits only and no leading zero; a number past 32 bits is refused by the parse, and past `high` by the range.
    if digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u32 = digits.parse().ok()?;
    (low..=high).contains(&n).then_some(n)
}

/// DiaCraft's own marker a name is: `DiaCraft_20_end_20_` and a number from 1 to 45 with no sign and no leading zero, then, optionally, `_20_t`
/// and a band class from 1 to 99 written the same way; or [`DIAMOND`] alone, with no band (the filled diamond). Any other spelling is no marker of DiaCraft's.
pub(crate) fn parse_marker(name: &str) -> Option<OwnMarker> {
    let rest = name.strip_prefix(MARKER_PREFIX)?;
    let at = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    let (digits, tail) = rest.split_at(at);
    if digits == "254" {
        return tail.is_empty().then_some(OwnMarker { number: DIAMOND, band: None });
    }
    let number = plain_number(digits, 1, 45)?;
    if tail.is_empty() {
        return Some(OwnMarker { number, band: None });
    }
    let band = plain_number(tail.strip_prefix(BAND_SUFFIX)?, 1, 99)?;
    Some(OwnMarker { number, band: Some(band) })
}

/// The number DiaCraft's own marker of this name draws: `DiaCraft_20_end_20_<n>` for 1 to 45, with the band suffix or none.
pub(crate) fn own_marker(name: &str) -> Option<u32> {
    parse_marker(name).map(|m| m.number)
}

/// A line end's two cells.
#[expect(clippy::cast_precision_loss, reason = "the size class is a place in SIZE_BASES (0 to 6), exact in f64")]
fn line_end(r: &mut Reader, view: &View<'_>, base: &Base, props: (P, P, P), cells_named: (&'static str, &'static str), out: &mut Out) {
    let g = Kind::Graphic;
    let (end, width, centre) = props;
    let (arrow, size) = cells_named;
    let Some((Typed::Marker(marker), _)) = view.typed(r, g, end) else { return };
    let n = match marker {
        Marker::Empty => {
            out.direct.push((arrow, cells::plain(0.0)));
            return;
        }
        Marker::Missing | Marker::Unresolved => {
            r.warn("marker_not_found", || "a line names a marker the drawing does not have; it draws no line end".to_owned());
            out.direct.push((arrow, cells::plain(0.0)));
            return;
        }
        Marker::Other(stand) => {
            let centred = view.value(r, g, centre) == Some("true");
            foreign_end(r, view, base, (stand.number(centred), width), cells_named, out);
            return;
        }
        Marker::Own(n) => *n,
    };
    // The filled diamond is the marker of a custom end (254), which the drawing's own data says: the markup says number 4 (the stand-in of every custom end) and the class its width
    // gives, so that a file read without DiaCraft's data draws what a plain reader draws for a custom end, and a file read with it takes the cell back from tier 2.
    out.direct.push((arrow, cells::plain(f64::from(if n == DIAMOND { 4 } else { n }))));
    let weight_pt = view.length(r, g, P::StrokeWidth).map_or(base.weight, |l| l.inches) * 72.0;
    // A width no class is within the tolerance of takes the nearest class, and is kept; with no width, and for the filled diamond on a line of no
    // weight, the size is the stand-in 2.
    let (class, off) = view.length(r, g, width).and_then(|w| nearest_class(n, weight_pt, w.inches * 72.0)).unwrap_or((2, f64::INFINITY));
    if off > WIDTH_TOLERANCE {
        r.keep("marker_width");
    }
    out.direct.push((size, cells::plain(class as f64)));
}

/// The cells of another program's line end: the number of its outline and the size class whose width is nearest the marker's. The marker is
/// kept, and no width, or a percentage, is 0.2 cm; a width of 0 draws no end.
#[expect(clippy::cast_precision_loss, reason = "the size class is a place in SIZE_BASES (0 to 6), exact in f64")]
fn foreign_end(r: &mut Reader, view: &View<'_>, base: &Base, (number, width): (u8, P), (arrow, size): (&'static str, &'static str), out: &mut Out) {
    let g = Kind::Graphic;
    r.keep("marker");
    let marker_width = view.length(r, g, width).map_or(NO_MARKER_WIDTH, |w| w.inches);
    if marker_width <= 0.0 {
        out.direct.push((arrow, cells::plain(0.0)));
        return;
    }
    out.other_ends.push(arrow);
    out.direct.push((arrow, cells::plain(f64::from(number))));
    let weight_pt = view.length(r, g, P::StrokeWidth).map_or(base.weight, |l| l.inches).max(0.0) * 72.0;
    let class = nearest_class(u32::from(number), weight_pt, marker_width * 72.0).map_or(2, |(class, _)| class);
    out.direct.push((size, cells::plain(class as f64)));
}

/// The text-block cells of graphic properties.
pub(crate) fn text_block(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let g = Kind::Graphic;
    if own(g, P::TextareaVerticalAlign) {
        match view.value(r, g, P::TextareaVerticalAlign) {
            Some("top") => out.direct.push(("VerticalAlign", cells::plain(0.0))),
            Some("middle") => out.direct.push(("VerticalAlign", cells::plain(1.0))),
            Some("bottom") => out.direct.push(("VerticalAlign", cells::plain(2.0))),
            // LibreOffice draws justified words at the top.
            Some("justify") => {
                r.keep("property_value");
                out.direct.push(("VerticalAlign", cells::plain(0.0)));
            }
            Some(_) => r.keep("property_value"),
            None => {}
        }
    }
    for (side, cell) in
        [(P::PaddingTop, "TopMargin"), (P::PaddingBottom, "BottomMargin"), (P::PaddingLeft, "LeftMargin"), (P::PaddingRight, "RightMargin")]
    {
        if (own(g, side) || own(g, P::Padding))
            && let Some(margin) = padding(r, view, side)
        {
            out.direct.push((cell, margin));
        }
    }
}

/// The script type of the letters a text reads through, for the one language of a run: the type most of the **letters** belong to, a letter being
/// a character of a script of its own (digits, punctuation and spaces are of none), and **a tie goes to the Latin type, then the Asian one** (the Latin triplet is the one a run
/// with no letters reads, so it wins where the letters do not say). Every byte is a unit of the work, charged before the walk.
pub(crate) fn script_type_of<'t>(r: &mut Reader, text: impl Iterator<Item = &'t str>) -> FontSlot {
    let mut letters = crate::lang::Letters::default();
    for piece in text {
        r.text_units(piece.len());
        letters.add(piece);
    }
    letters.slot()
}

/// Whether two cells of a conversion hold the same value and the same formula text, in work that a style's strings do not lengthen.
///
/// **A long text is told by where it is held.** A text longer than [`cells::SHORT_TEXT`] in a cell of a conversion is a style's text (a
/// font's family, a bullet's characters), and every such text is one shared value for each distinct text (`StyleTexts::value`, made by
/// `Reader::shared_value`): two cells that show equal long texts show one value, at one address, and two cells that show different long
/// texts show different values. So two long texts are the same when they are the same bytes in memory, and not the same otherwise, and no
/// byte is read, whatever their length: a million-character family shown by thousands of shape-style pairs is compared by an address each
/// time. A short text is compared as it is, at most [`cells::SHORT_TEXT`] bytes, and counted
/// ([`crate::ReadWork::compared_bytes`]); texts of different lengths are different without a byte read.
///
/// **A formula text is told the same way,** and none of a conversion's cells holds one: the cells it makes come from `cells::plain`,
/// `cells::length`, `cells::text` and a shared value, which write a value and no formula, and a style gives values and no formula (a test
/// reads a style that states every property and finds none). The formulas the reader writes are its own short texts, on shapes' geometry.
/// Were one ever to be added, it would be told by the address of its parse (`Forms` shares one parse for each text it keeps).
///
/// **A text not told by this is not wrongly told the same.** A long text that is not a shared value and is a copy of another's bytes would
/// be called different; the answer is then "write the cell", which keeps a cell equal to what its link gives, and never drops one that
/// differs. No cell of a conversion has such a text.
pub(crate) fn same_cell(r: &mut Reader, a: &Cell, b: &Cell) -> bool {
    same_text(r, a.value.as_ref().map(diacraft_doc::Value::text), b.value.as_ref().map(diacraft_doc::Value::text))
        && same_text(r, a.formula.text(), b.formula.text())
        && a.is_automatic_colour() == b.is_automatic_colour()
}

/// Whether two optional texts are the same: both missing, or both there and the same by the rule of [`same_cell`].
fn same_text(r: &mut Reader, a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => {
            if std::ptr::eq(x, y) {
                return true;
            }
            if x.len() != y.len() || x.len() > cells::SHORT_TEXT {
                return false;
            }
            r.compared_bytes(x.len());
            x == y
        }
        (None, None) => true,
        _ => false,
    }
}

/// The tab stops as a `Tabs` row's cells: `Position<j>` and `Alignment<j>` for each stop `j` from 0.
pub(crate) fn tab_cells(tabs: &[Tab]) -> Vec<(String, Cell)> {
    let mut out = Vec::with_capacity(tabs.len() * 2);
    for (j, tab) in tabs.iter().enumerate() {
        out.push((format!("Position{j}"), cells::length(tab.position.inches, tab.position.unit.word())));
        out.push((format!("Alignment{j}"), cells::plain(f64::from(tab.alignment))));
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/styling/props/tests.rs"]
mod tests;
