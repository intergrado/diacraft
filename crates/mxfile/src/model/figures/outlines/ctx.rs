//! What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.

use crate::model::figures::lengths::Len;
use crate::style::{Direction, Style};

/// What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.
pub(in crate::model) struct Ctx<'a> {
    pub(in crate::model) style: &'a Style,
    /// The box in px.
    pub(in crate::model) w: f64,
    pub(in crate::model) h: f64,
    pub(in crate::model) direction: Direction,
    /// Whether the body of a swimlane or of a frame takes the fill (its colour is the header's or the tab's).
    pub(in crate::model) body_filled: bool,
    /// The lines across that the stairs of a floor plan have, when a shape that was opened shows them already; `None` by the width of the box.
    pub(in crate::model) steps: Option<usize>,
}

impl<'a> Ctx<'a> {
    /// What the outline of a shape of `style` in a box of `size` px turned by `direction` is built from, when it has no body fill and shows no stair yet.
    pub(in crate::model) fn of(style: &'a Style, (w, h): (f64, f64), direction: Direction) -> Ctx<'a> {
        Ctx { style, w, h, direction, body_filled: false, steps: None }
    }

    /// Whether `direction` turns the outline a quarter: the shape is then built in a box of swapped sides.
    pub(in crate::model) fn quarter(&self) -> bool {
        matches!(self.direction, Direction::South | Direction::North)
    }

    /// The box the shape is built in: the box, with its sides swapped for a quarter turn.
    pub(super) fn frame(&self) -> (f64, f64) {
        if self.quarter() { (self.h, self.w) } else { (self.w, self.h) }
    }

    /// The width and the height of the box the shape is built in, as lengths of the sides of the shape's own.
    pub(super) fn sides(&self) -> (Len, Len) {
        if self.quarter() { (Len::HEIGHT, Len::WIDTH) } else { (Len::WIDTH, Len::HEIGHT) }
    }
}
