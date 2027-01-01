//! What a `style` says of the room round a block and of its lines (S-R25, S-R62).

use super::colour_with_opacity;
use super::length::{Length, Unit};
use crate::html::Rgb;

/// The side a property's end names.
const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

/// No room: what `auto` and a percentage are in a margin, a padding and a `text-indent`.
const NONE: Length = Length { value: 0.0, unit: Unit::Px };

/// The declarations of a `style` that place a paragraph, each as written: the element's own size resolves them. A side is `[top, right, bottom, left]`.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::html) struct BoxStyle {
    pub(in crate::html) margin: [Option<Length>; 4],
    pub(in crate::html) padding: [Option<Length>; 4],
    pub(in crate::html) indent: Option<Length>,
    pub(in crate::html) line: Option<LineValue>,
    pub(in crate::html) list_inside: Option<bool>,
    /// The background color behind the element's words; `None` for none and for a clear one.
    pub(in crate::html) ground: Option<Rgb>,
}

/// What a `line-height` says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::html) enum LineValue {
    Normal,
    /// A share of the size of each run, which the elements inside inherit as a share.
    Number(f64),
    /// A share of the element's own size, or a length, which the elements inside inherit as a length.
    Length(Length),
}

impl BoxStyle {
    /// One declaration: nothing for a property that places no paragraph, and for a value of another form.
    pub(in crate::html) fn declare(&mut self, name: &str, value: &str) {
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "margin" => sides(&mut self.margin, value, true),
            "padding" => sides(&mut self.padding, value, false),
            "text-indent" => self.indent = room(value, true).or(self.indent),
            "line-height" => self.line = line_value(value).or(self.line),
            "list-style-position" => self.list_inside = inside(value).or(self.list_inside),
            "background-color" => self.paint(value),
            // The shorthand counts when it is one color and no more, or `none`.
            "background" if value.eq_ignore_ascii_case("none") => self.ground = None,
            "background" => self.paint(value),
            _ => {
                if let Some(side) = side_of(&lower, "margin-") {
                    one(&mut self.margin, side, value, true);
                } else if let Some(side) = side_of(&lower, "padding-") {
                    one(&mut self.padding, side, value, false);
                }
            }
        }
    }

    /// Takes `value` as the background color; a value that is no color says nothing.
    fn paint(&mut self, value: &str) {
        if let Some(color) = colour_with_opacity(value) {
            self.ground = (color.a > 0).then_some(color);
        }
    }
}

fn side_of(name: &str, prefix: &str) -> Option<usize> {
    let end = name.strip_prefix(prefix)?;
    SIDES.iter().position(|side| *side == end)
}

/// The value of one side of a `margin` or a `padding`: `auto` and a percentage are 0, a negative one is there only where `negative` allows it.
fn room(value: &str, negative: bool) -> Option<Length> {
    if value.eq_ignore_ascii_case("auto") {
        return Some(NONE);
    }
    let length = Length::parse(value)?;
    if length.value < 0.0 && !negative {
        return None;
    }
    match length.unit {
        Unit::Percent => Some(NONE),
        Unit::Number if length.value != 0.0 => None,
        _ => Some(length),
    }
}

fn one(sides: &mut [Option<Length>; 4], side: usize, value: &str, negative: bool) {
    if let (Some(slot), Some(length)) = (sides.get_mut(side), room(value, negative)) {
        *slot = Some(length);
    }
}

/// The `margin` or `padding` shorthand of one to four values: all of it, or none when one of them is of another form.
fn sides(into: &mut [Option<Length>; 4], value: &str, negative: bool) {
    let mut words = value.split_ascii_whitespace();
    let mut given = [None; 4];
    for slot in &mut given {
        let Some(word) = words.next() else { break };
        let Some(length) = room(word, negative) else { return };
        *slot = Some(length);
    }
    if words.next().is_some() {
        return;
    }
    let [Some(top), right, bottom, left] = given else { return };
    let right = right.unwrap_or(top);
    *into = [Some(top), Some(right), Some(bottom.unwrap_or(top)), Some(left.unwrap_or(right))];
}

fn line_value(value: &str) -> Option<LineValue> {
    if value.eq_ignore_ascii_case("normal") {
        return Some(LineValue::Normal);
    }
    let length = Length::parse(value)?;
    if length.value < 0.0 {
        return None;
    }
    Some(if length.unit == Unit::Number { LineValue::Number(length.value) } else { LineValue::Length(length) })
}

fn inside(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "inside" => Some(true),
        "outside" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/html/css/box_style/tests.rs"]
mod tests;
