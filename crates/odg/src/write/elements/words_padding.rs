//! The paddings that put the words of a connector where the drawing shows them in a program that puts them in the middle of the upright box round the line it draws and moves them from there by the
//! paddings of its text area (`docs/commands/connectors.md`, the label). Lengths on the paper.

use diacraft_doc::{Sheet, route_row};
use diacraft_geom::kurbo::{CubicBez, Point, Rect, Shape as _, Size};

use crate::read::Affine;
use crate::write::elements::own;
use crate::write::markup;
use crate::write::splice::shapes::route::Seg;

/// The least distance from the middle of the box that the paddings carry, in inches on the paper: a path holds hundredths of a millimetre.
const LEAST_OFFSET: f64 = 0.001;

/// A side of the box shorter than this, in inches on the paper, has no length in a path of hundredths of a millimetre.
const NO_SIDE: f64 = 0.5 / 2540.0;

/// The margin of a side that holds none, where the other side of its pair holds one: 4 points.
const DEFAULT_MARGIN: f64 = 4.0 / 72.0;

/// The paddings that move the words: left and right, and top and bottom. `None` for a pair that the drawing's own margins stay for: the words stand in the middle of the box that way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::write) struct WordsPadding {
    pub(in crate::write) across: Option<[f64; 2]>,
    pub(in crate::write) down: Option<[f64; 2]>,
}

/// The edge of their block that words stand by, when they are not in its middle.
#[derive(Clone, Copy)]
enum Edge {
    Top,
    Bottom,
}

/// The paddings of the words of the connector whose own sheet is `sheet`, in a parent whose map to the page is `outer`, for a program that draws it along `line` (page inches, y up).
/// `margins` are its `LeftMargin`, `RightMargin`, `TopMargin` and `BottomMargin` cells. Words that run down, and a line with no box, take none.
pub(in crate::write) fn words_padding(sheet: &Sheet, outer: &Affine, line: &[Seg], margins: [Option<f64>; 4]) -> WordsPadding {
    let upright = own::cell_number(sheet, "TextDirection") == Some(0.0);
    let (Some((middle, sides)), Some(words), true) = (boxed(line), block_at(sheet, outer, 0.0), upright) else { return WordsPadding::default() };
    let [left, right, top, bottom] = margins;
    let down = match edge(sheet) {
        None => pair(middle.y - words.y, sides.height, (top, bottom)),
        Some(Edge::Top) => block_at(sheet, outer, 0.5)
            .and_then(|at| moved_from_edge(middle.y + sides.height / 2.0 - at.y, top))
            .map(|moved| [moved, bottom.unwrap_or(DEFAULT_MARGIN)]),
        Some(Edge::Bottom) => block_at(sheet, outer, -0.5)
            .and_then(|at| moved_from_edge(at.y - (middle.y - sides.height / 2.0), bottom))
            .map(|moved| [top.unwrap_or(DEFAULT_MARGIN), moved]),
    };
    WordsPadding { across: pair(words.x - middle.x, sides.width, (left, right)), down }
}

/// The edge that words of another program's connector stand by: their block is as high as the box of the line, so it moves their padding and not their middle.
fn edge(sheet: &Sheet) -> Option<Edge> {
    if !route_row::words_in_box(sheet) || as_high_as_its_words(sheet) {
        return None;
    }
    // (A connector with no cell of its own for the place has its words in the middle: the reader gives it none.)
    match sheet.cell("VerticalAlign")?.value.as_ref()?.number() {
        Some(0.0) => Some(Edge::Top),
        Some(2.0) => Some(Edge::Bottom),
        _ => None,
    }
}

/// The padding of the side that words stand by, when their block's edge lies `past` inside the box's edge (inches of the drawing) and the element's margin is `held`: none when the edges meet, and
/// none for a padding below zero, which an element cannot say.
fn moved_from_edge(past: f64, held: Option<f64>) -> Option<f64> {
    let past = crate::paper::on_paper(past);
    let padding = held.unwrap_or(DEFAULT_MARGIN) + past;
    (past.abs() > LEAST_OFFSET && padding >= 0.0).then_some(padding)
}

/// The two paddings of one way, for words `offset` from the middle of a side `side` long (inches of the drawing), with the margins `(first, second)` that the drawing shows them by.
fn pair(offset: f64, side: f64, (first, second): (Option<f64>, Option<f64>)) -> Option<[f64; 2]> {
    let offset = crate::paper::on_paper(offset);
    if offset.abs() <= LEAST_OFFSET {
        return None;
    }
    // The margins move the words by half their difference here too.
    let margin = |held: Option<f64>| held.unwrap_or(DEFAULT_MARGIN);
    let shift = if first.is_none() && second.is_none() { 0.0 } else { (margin(first) - margin(second)) / 2.0 };
    Some(insets(offset + shift, crate::paper::on_paper(side)).unwrap_or([0.0, 0.0]))
}

/// The insets that move the words by `offset` from the middle of a side `side` long. Past half the side a program moves them by a quarter of what the insets differ past the side itself (measured with
/// LibreOffice 26.8), and a side of no length moves them as a long one does.
fn insets(offset: f64, side: f64) -> Option<[f64; 2]> {
    centered_padding(offset, side).or_else(|| {
        let past = if side < NO_SIDE { 2.0 * offset.abs() } else { 4.0 * offset.abs() - side };
        let pair = if offset > 0.0 { [past, 0.0] } else { [0.0, past] };
        (past.is_finite() && past > 0.0).then_some(pair)
    })
}

/// The centre of the padded area moves by half the difference between its two insets.
pub(in crate::write) fn centered_padding(offset: f64, width: f64) -> Option<[f64; 2]> {
    let inset = 2.0 * offset;
    (width.is_finite() && inset.abs() < width && !markup::lengths::same(inset, 0.0)).then(|| [inset.max(0.0), (-inset).max(0.0)])
}

/// Whether the block of the words of `sheet` is as high as its words, so that they stand in its middle whatever their place along its height says.
pub(in crate::write) fn as_high_as_its_words(sheet: &Sheet) -> bool {
    sheet.cell("TxtHeight").and_then(|height| height.formula.text()).is_some_and(|formula| formula.contains("TEXTHEIGHT"))
}

/// The place on the page (inches, y up) that lies `up` of the text block's height above the block's middle: the block is placed in the shape's frame by its pin, its turn and its local pin.
fn block_at(sheet: &Sheet, outer: &Affine, up: f64) -> Option<Point> {
    let number = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|n| n.is_finite());
    let (width, height) = (own::cell_number(sheet, "Width")?, own::cell_number(sheet, "Height")?);
    let size = (number("TxtWidth").unwrap_or(width), number("TxtHeight").unwrap_or(height));
    let pin = (number("TxtPinX").unwrap_or(width / 2.0), number("TxtPinY").unwrap_or(height / 2.0));
    let from_pin =
        (size.0 / 2.0 - number("TxtLocPinX").unwrap_or(size.0 / 2.0), size.1 / 2.0 - number("TxtLocPinY").unwrap_or(size.1 / 2.0) + up * size.1);
    let (sin, cos) = number("TxtAngle").unwrap_or(0.0).sin_cos();
    let local = (pin.0 + from_pin.0 * cos - from_pin.1 * sin, pin.1 + from_pin.0 * sin + from_pin.1 * cos);
    let parent = own::local_to_parent(sheet)?.apply(local.0, local.1);
    let (x, y) = outer.apply(parent.0, parent.1);
    (x.is_finite() && y.is_finite()).then_some(Point::new(x, y))
}

/// The middle and the sides of the upright box round `line`, a curve with its bulge.
fn boxed(line: &[Seg]) -> Option<(Point, Size)> {
    let mut pen = Point::ZERO;
    let mut all: Option<Rect> = None;
    for seg in line {
        let (part, end) = match *seg {
            Seg::Move(p) | Seg::Line(p) => (Rect::from_points(p, p), Point::from(p)),
            Seg::Curve(a, b, p) => (CubicBez::new(pen, a.into(), b.into(), p.into()).bounding_box(), Point::from(p)),
        };
        all = Some(all.map_or(part, |so_far| so_far.union(part)));
        pen = end;
    }
    all.map(|rect| (rect.center(), rect.size()))
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/elements/words_padding/kani_proofs.rs"]
mod kani_proofs;
