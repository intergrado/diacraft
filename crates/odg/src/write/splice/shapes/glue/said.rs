//! What a `draw:glue-point` element of a file says of its point, and the same said for the pose its shape has now.
//!
//! LibreOffice places the element in the page's axes, from the box the shape takes up on the page, so the element is written again when that box moves under the shape. A
//! point the file placed from a side of the box (`draw:align`) or by a percentage keeps that form through whole quarter turns, which take the sides of the box to its sides. After any other turn
//! it is written as a new point is, as lengths from the middle.

use super::Frames;
use crate::read::values::units::{length, percent};
use crate::read::{Boxed, place_said, side_steps};
use crate::write::elements::geometry::GluePoint;

/// What a `draw:glue-point` element of the file says of its point, as written.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Said {
    pub x: String,
    pub y: String,
    pub align: Option<String>,
    pub way: Option<String>,
}

/// Where the point of an element is said to be: `svg:x`, `svg:y` and `draw:align`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Position {
    pub x: String,
    pub y: String,
    pub align: Option<&'static str>,
}

/// A direction or a side on the page, x to the right and y up.
pub(super) type Way = (f64, f64);

impl Said {
    /// The position in the form the file gave it, for the pose the shape has now: `None` for a point given as lengths from the middle, after a turn that is no whole number of quarter turns, and
    /// when a reader would not find `point` there.
    pub(super) fn turned(&self, point: &GluePoint, frames: &Frames<'_>) -> Option<Position> {
        let (right, up) = frames.quarter()?;
        let said = if percent(&self.x).is_some() && percent(&self.y).is_some() {
            // A percentage is read in the shape's own frame, which turns with it.
            Position { x: self.x.clone(), y: self.y.clone(), align: self.align.as_deref().map(|word| side_word(side_steps(word))) }
        } else {
            let (across, high) = side_steps(self.align.as_deref()?);
            let side = (across * right.0 + high * up.0, across * right.1 + high * up.1);
            // The lengths run right and down the page from the side: each axis takes the length of the axis that went there.
            let x = if right.0 == 0.0 { signed(&self.y, up.0 > 0.0)? } else { signed(&self.x, right.0 < 0.0)? };
            let y = if up.1 == 0.0 { signed(&self.x, right.1 > 0.0)? } else { signed(&self.y, up.1 < 0.0)? };
            Position { x, y, align: Some(side_word(side)) }
        };
        let (w, h) = frames.now.size;
        let read = place_said((&said.x, &said.y, said.align), frames.now.size, frames.now.place)?;
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * (1.0 + b.abs());
        (near(read.0, point.x * w) && near(read.1, point.y * h)).then_some(said)
    }
}

/// `draw:escape-direction` for a point of a shape that is written again: **its way out turned with the shape, to the nearest side of the page**, and `auto` where two sides are as near. A point
/// with none has none, but the axis the file said (`horizontal`, `vertical`) turns likewise. A point's cells and its place give the way out as [`crate::glue_way`] reads it; where the word of the file is
/// the other way along the same line, through the shape, the word stands.
pub(super) fn way_out(point: &GluePoint, said: Option<&Said>, frames: &Frames<'_>) -> &'static str {
    let Some(way) = point.way else {
        let axis = match said.and_then(|said| said.way.as_deref()) {
            Some("horizontal") => frames.carried((1.0, 0.0)),
            Some("vertical") => frames.carried((0.0, 1.0)),
            _ => None,
        };
        return match axis.and_then(nearest) {
            Some("left" | "right") => "horizontal",
            Some(_) => "vertical",
            None => "auto",
        };
    };
    // The way out of a shape whose box is not measured is read in its own frame.
    let own_frame = frames.now.place.boxed == Boxed::Own;
    let by_cells = if own_frame { way } else { frames.now.place.page_direction(way) };
    let word = said.and_then(|said| word_direction(said.way.as_deref()?));
    let by_word = word.and_then(|word| if own_frame { Some(word) } else { frames.carried(word) });
    let on_page = by_word.filter(|word| word.0 * by_cells.0 + word.1 * by_cells.1 < 0.0).unwrap_or(by_cells);
    nearest(on_page).unwrap_or("auto")
}

/// The direction a word of `draw:escape-direction` names, `None` for one that names no side.
pub(super) fn word_direction(word: &str) -> Option<Way> {
    match word {
        "left" => Some((-1.0, 0.0)),
        "right" => Some((1.0, 0.0)),
        "up" => Some((0.0, 1.0)),
        "down" => Some((0.0, -1.0)),
        _ => None,
    }
}

/// The side of the page a direction points to most, `None` when two are as near or it points nowhere.
fn nearest((x, y): Way) -> Option<&'static str> {
    let further = x.abs() - y.abs();
    if !further.is_finite() || further.abs() <= 1e-9 * x.abs().max(y.abs()).max(1e-9) {
        return None;
    }
    Some(match (further > 0.0, x > 0.0, y > 0.0) {
        (true, true, _) => "right",
        (true, false, _) => "left",
        (false, _, true) => "up",
        (false, _, false) => "down",
    })
}

/// The word of `draw:align` for a side or a corner of the box.
fn side_word((across, high): Way) -> &'static str {
    let row = |left, middle, right| {
        if across < 0.0 {
            left
        } else if across > 0.0 {
            right
        } else {
            middle
        }
    };
    if high > 0.0 {
        row("top-left", "top", "top-right")
    } else if high < 0.0 {
        row("bottom-left", "bottom", "bottom-right")
    } else {
        row("left", "center", "right")
    }
}

/// The length `text` as written, or the same the other way when `turned`: `None` for a text to turn that is no length.
fn signed(text: &str, turned: bool) -> Option<String> {
    if !turned || length(text)?.inches == 0.0 {
        return Some(text.to_owned());
    }
    Some(text.strip_prefix('-').map_or_else(|| format!("-{text}"), str::to_owned))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/glue/said/tests.rs"]
mod tests;
