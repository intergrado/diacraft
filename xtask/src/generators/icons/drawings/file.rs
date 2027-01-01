//! One drawing of a master, read from its file.
//!
//! The file is an `svg` whose `viewBox` is the master's box, with `path` elements from back to front. The class of a path says what paints it:
//! `outline` is closed and takes the shape's fill and line (its fill alone with no stroke), `line` takes the shape's line, `solid` is closed and filled in the line's colour, and
//! `colour` keeps the colours it names. A `text` shows where words stand and is left out: the words are the master's own. On the root, `data-goes`
//! says where the drawing goes (nothing: on the shape itself; `family`: its family draws it; else the name of a member). `data-square` is for a master whose
//! box is a narrow strip of its picture: `Width` or `Height`, the side of the box that the square drawing is as long as, and the place of the file that stands on
//! the middle of the box. `data-line="drawn"` gives the
//! shape the drawing's line in place of its own, and a number there is the width in the file that stands for the shape's own line, in place of the first
//! stroke's. Everything else is refused in words.

use super::layers::marked;
use super::part::{Ink, Part, Stroke};
use crate::generators::icons::filled;
use crate::generators::icons::svg::{path_runs, plain_number};

/// The most XML nodes of one drawing, and the most paths.
const MAX_XML_NODES: u32 = 512;
const MAX_PATHS: usize = 64;
/// Two strokes whose widths differ by no more than this share are one: nobody sees the difference, and a shape has one line.
const SAME_WIDTH: f64 = 0.12;
/// Units of the view box to an inch.
const TO_INCH: f64 = 100.0;

/// One drawing, read.
pub(super) struct Drawing {
    /// The view box: its left and top edges, its width and its height.
    view: [f64; 4],
    /// The member the drawing goes on, `family` for one its family draws, `None` for the shape itself.
    pub(super) goes: Option<String>,
    /// The square the drawing stands on, where it reaches past the master's box.
    pub(super) square: Option<Square>,
    /// The weight the drawing gives the shape's own line, in inches, where it gives one.
    pub(super) weight: Option<f64>,
    /// The paths, from back to front.
    pub(super) parts: Vec<Part>,
}

/// A square on the middle of the master's box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Square {
    /// The side of the box it is as long as: `Width` or `Height`.
    pub(super) side: &'static str,
    /// The place of the drawing that stands on the middle of the box, in shares of the square, y up.
    pub(super) at: (f64, f64),
}

impl Drawing {
    /// A point of the file as shares of the box, y up.
    pub(super) fn share(&self, at: (f64, f64)) -> (f64, f64) {
        share_of(self.view, at)
    }
}

/// A point of a file as shares of its `view` box, y up.
fn share_of([left, top, width, height]: [f64; 4], (x, y): (f64, f64)) -> (f64, f64) {
    ((x - left) / width, 1.0 - (y - top) / height)
}

/// Reads one file. The error says in words what is wrong, with no path.
pub(super) fn read(bytes: &[u8]) -> Result<Drawing, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8 XML".to_owned())?;
    let options = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: MAX_XML_NODES, ..roxmltree::ParsingOptions::default() };
    let xml = roxmltree::Document::parse_with_options(text, options).map_err(|e| format!("not XML the importer reads: {e}"))?;
    let root = xml.root_element();
    if root.tag_name().name() != "svg" {
        return Err("the root element is not an `svg` element".to_owned());
    }
    only(root, &["width", "height", "viewBox", "data-goes", "data-square", "data-line"])?;
    let view = view_box(root.attribute("viewBox").ok_or("`svg` has no `viewBox`")?)?;
    let paths: Vec<roxmltree::Node<'_, '_>> = root.children().filter(|n| n.is_element() && n.tag_name().name() != "text").collect();
    if paths.is_empty() || paths.len() > MAX_PATHS {
        return Err(format!("a drawing holds from 1 to {MAX_PATHS} paths"));
    }
    // The first stroke in the shape's line is the shape's own line, and the others are said against it.
    let of_the_line = |n: &roxmltree::Node<'_, '_>| matches!(n.attribute("class"), Some("outline" | "line")).then(|| width_of(*n).ok()).flatten();
    let told = root.attribute("data-line").and_then(plain_number).filter(|w| *w > 0.0);
    let own = told.or_else(|| paths.iter().filter_map(of_the_line).find(|w| *w > 0.0));
    // A drawing in the shape's own colours alone gives the line of its first stroke.
    let first = own.or_else(|| paths.iter().filter_map(|n| width_of(*n).ok()).find(|w| *w > 0.0));
    let grain = view[2].max(view[3]) / 400.0;
    let parts = paths.iter().enumerate().map(|(at, n)| part(at, *n, own.unwrap_or(1.0), grain)).collect::<Result<Vec<_>, _>>()?;
    let weight = match root.attribute("data-line") {
        None => None,
        Some(_) if told.is_some() => None,
        Some("drawn") => Some(first.ok_or("`data-line` is given and no path has a stroke")? / TO_INCH),
        Some(_) => return Err("`data-line` is `drawn`, a width of the drawing or left out".to_owned()),
    };
    let goes = root.attribute("data-goes").map(str::to_owned);
    if goes.as_deref().is_some_and(|g| g.is_empty() || g.len() > 40 || !g.bytes().all(|b| b.is_ascii_alphanumeric() || b == b' ')) {
        return Err("`data-goes` is `family` or the name of a member".to_owned());
    }
    let square = root.attribute("data-square").map(|text| square(text, view)).transpose()?;
    if square.is_some() && goes.is_some() {
        return Err("a drawing has `data-goes` or `data-square`, not both".to_owned());
    }
    Ok(Drawing { view, goes, square, weight, parts: marked(parts) })
}

/// Reads `data-square`: a side of the box and a point of the file, whose `view` box is a square.
fn square(text: &str, view: [f64; 4]) -> Result<Square, String> {
    let mut words = text.split_ascii_whitespace();
    let side = match words.next() {
        Some("Width") => Some("Width"),
        Some("Height") => Some("Height"),
        _ => None,
    };
    let point: Option<Vec<f64>> = words.map(plain_number).collect();
    let [_, _, width, height] = view;
    match (side, point.as_deref()) {
        (Some(_), Some(_)) if (width - height).abs() > 1e-9 => Err("a drawing with `data-square` has a `viewBox` as wide as it is high".to_owned()),
        (Some(side), Some(&[x, y])) => Ok(Square { side, at: share_of(view, (x, y)) }),
        _ => Err("`data-square` is `Width` or `Height` and the point of the drawing on the middle of the box".to_owned()),
    }
}

/// Fails on an attribute of `node` that is not one of `names`.
fn only(node: roxmltree::Node<'_, '_>, names: &[&str]) -> Result<(), String> {
    match node.attributes().find(|a| a.namespace().is_some() || !names.contains(&a.name())) {
        Some(other) => Err(format!("unsupported attribute `{}` on `{}`", other.name().escape_debug(), node.tag_name().name().escape_debug())),
        None => Ok(()),
    }
}

fn view_box(text: &str) -> Result<[f64; 4], String> {
    let numbers: Option<Vec<f64>> = text.split_ascii_whitespace().map(plain_number).collect();
    match numbers.as_deref() {
        Some(&[x, y, w, h]) if w > 0.0 && h > 0.0 => Ok([x, y, w, h]),
        _ => Err("`viewBox` needs four numbers with a width and a height above 0".to_owned()),
    }
}

/// The width of the stroke of a path, 0 for a path with none.
fn width_of(node: roxmltree::Node<'_, '_>) -> Result<f64, String> {
    if matches!(node.attribute("stroke"), None | Some("none")) {
        return Ok(0.0);
    }
    let width = node.attribute("stroke-width").map_or(Some(1.0), plain_number);
    width.filter(|w| *w >= 0.0).ok_or_else(|| "`stroke-width` must be a number of 0 or more".to_owned())
}

/// One path: its class, its paints against the shape's own line `own` units wide, and its runs.
fn part(at: usize, node: roxmltree::Node<'_, '_>, own: f64, grain: f64) -> Result<Part, String> {
    if node.tag_name().name() != "path" {
        return Err(format!("unsupported element `{}`: a drawing holds `path` and `text`", node.tag_name().name().escape_debug()));
    }
    only(node, &["class", "d", "fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-dasharray"])?;
    let class = node.attribute("class").ok_or("a `path` has no `class`")?;
    let (fill, stroke) = (paint(node.attribute("fill"))?, paint(node.attribute("stroke"))?);
    let width = width_of(node)?;
    let (white, black) = (Some([255, 255, 255]), Some([0, 0, 0]));
    let inks = match class {
        "outline" if fill == white && (stroke == black || stroke.is_none()) => (Some(Ink::Fill), stroke.map(|_| Ink::Line)),
        "line" if fill.is_none() && stroke == black => (None, Some(Ink::Line)),
        "solid" if fill == black && stroke.is_none() => (Some(Ink::Line), None),
        "colour" => (fill.map(Ink::Colour), stroke.map(Ink::Colour)),
        "outline" | "line" | "solid" => return Err(format!("a path of the class `{class}` is painted in other colours than its class")),
        other => return Err(format!("unknown class `{}`", other.escape_debug())),
    };
    let dashed = node.attribute("stroke-dasharray").is_some();
    let relative = |w: f64| if (w / own - 1.0).abs() <= SAME_WIDTH { 1.0 } else { w / own };
    let stroke =
        inks.1.filter(|_| width > 0.0).map(|ink| Stroke { ink, width: if ink == Ink::Line { relative(width) } else { width / TO_INCH }, dashed });
    let runs = path_runs(node.attribute("d").ok_or("a `path` has no `d`")?)?;
    if runs.is_empty() || (inks.0.is_some() && runs.iter().any(|(_, closed)| !closed)) {
        return Err("a path draws nothing, or is filled and not closed".to_owned());
    }
    Ok(Part::new(at, (inks.0, stroke), width, runs.into_iter().map(|(run, _)| run).collect(), grain))
}

/// A paint: `none`, a name the drawings use, or `#rrggbb`.
fn paint(text: Option<&str>) -> Result<Option<[u8; 3]>, String> {
    match text {
        None | Some("none") => Ok(None),
        Some("white") => Ok(Some([255, 255, 255])),
        Some("black") => Ok(Some([0, 0, 0])),
        Some(other) => filled::colour(other).map(Some).ok_or_else(|| format!("unknown colour `{}`", other.escape_debug())),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/xtask/src/generators/icons/drawings/file/tests.rs"]
mod tests;
