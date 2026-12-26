//! A Text callout whose value takes more than a line is as high as its words: its height is the greater of its line and its text, so that the items under it move along.
//!
//! The value's block grows with the callout; the label stays on the value's row, or keeps its line at the top or the foot. A value of one line gives the numbers the drawing of the
//! style has.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, ShapeList, Value};

use crate::draw::Problem;
use crate::draw::data_graphic::board::Board;
use crate::draw::data_graphic::build::{Part, UNITS_PER_INCH};
use crate::draw::data_graphic::{PART_ROW, TAG_PART, saved, user_value};
use crate::stencil::number_text;

/// How far two places of a callout may differ and be the same, in units.
const SAME: f64 = 1.0e-9;

/// Gives `member`, drawn from `board` with `k` drawing units to a paper inch, the height of its words, and its value and label the places that go with it. A callout that shows no value is
/// left as it is.
pub(super) fn follow_words(member: &mut Shape, board: &Board, k: f64) -> Result<(), Problem> {
    let part = |name: &str| board.parts.iter().find(|p| p.name == name);
    let Some(value) = part(TAG_PART) else { return Ok(()) };
    let drawn = |name: &str| member.children.iter().find(|c| user_value(c, PART_ROW).as_deref() == Some(name)).map(|c| c.id);
    let Some(tag) = drawn(TAG_PART) else { return Ok(()) };
    let unit = k / UNITS_PER_INCH;
    let (_, value_top, _, line) = value.frame;
    let value_foot = board.size.1 - value_top - line;
    let (high, around) = (board.size.1 * unit, (value_top + value_foot) * unit);
    let group = member.id;
    // The member is its line high, and no lower than its words and what stands above and below them.
    let words = format!("TEXTHEIGHT(Sheet.{tag}!TheText,Sheet.{tag}!Width)+{} in", number_text(around));
    saved::set_cell(member, "Height", length(format!("MAX({} in,{words})", number_text(high)), high))?;
    let pin = (value_top - value_foot).abs() > SAME;
    let (beside, under) = ((value_foot - value_top) * unit, (value_foot + line * 0.5) * unit);
    let sign = if beside < 0.0 { '-' } else { '+' };
    let middle = format!("(Sheet.{group}!Height{sign}{} in)*0.5", number_text(beside.abs()));
    place(
        member,
        TAG_PART,
        Some(length(format!("Sheet.{group}!Height-{} in", number_text(around)), line * unit)),
        pin.then(|| length(middle, under)),
    )?;
    let Some(label) = part("label") else { return Ok(()) };
    place_label(member, label, board.size.1, (value_top, line), unit)
}

/// Keeps a label that stands above the value at the top of the callout, and one under it at the foot; one on the value's row stays in its middle, as it is.
fn place_label(member: &mut Shape, label: &Part, height: f64, (value_top, line): (f64, f64), unit: f64) -> Result<(), Problem> {
    let (_, top, _, tall) = label.frame;
    let own = length(format!("{} in", number_text(tall * unit)), tall * unit);
    let pin = if top + tall <= value_top + SAME {
        let down = (top + tall * 0.5) * unit;
        length(format!("Sheet.{}!Height-{} in", member.id, number_text(down)), height * unit - down)
    } else if top >= value_top + line - SAME {
        let up = (height - top - tall * 0.5) * unit;
        length(format!("{} in", number_text(up)), up)
    } else {
        return Ok(());
    };
    place(member, "label", Some(own), Some(pin))
}

/// Writes the `Height` and the `PinY` of the part of `member` called `name`, where they are given.
fn place(member: &mut Shape, name: &str, height: Option<Cell>, pin: Option<Cell>) -> Result<(), Problem> {
    let mut parts: Vec<Arc<Shape>> = member.children.iter().cloned().collect();
    for part in parts.iter_mut().filter(|p| user_value(p, PART_ROW).as_deref() == Some(name)) {
        let part = Arc::make_mut(part);
        for (cell, given) in [("Height", height.clone()), ("PinY", pin.clone())] {
            if let Some(given) = given {
                saved::set_cell(part, cell, given)?;
            }
        }
    }
    member.edit_members(|list| *list = ShapeList::from_vec(parts));
    Ok(())
}

/// A length in drawing units: a formula and what it gives now.
fn length(formula: String, value: f64) -> Cell {
    Cell::with_formula(&formula, Some(Value::from_text(&number_text(value)))).with_unit("IN")
}
