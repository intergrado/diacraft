//! The frame's size and units, and the box of the path, for turning quantities into cells.

use std::borrow::Cow;

use super::super::geometry::ViewBox;
use super::super::shapes::Units;
use super::super::stretch::{HEIGHT_REF, Stretch, WIDTH_REF};
use crate::read::elements::custom::Axis;
use crate::read::elements::custom::paren;
use crate::read::elements::custom::q::Q;
use crate::read::values::cells::{self};

/// The frame's size and units, and the box of the path, for turning quantities into cells. The box is the view box, and on a way that stretches as many times as long as it.
#[derive(Clone, Copy)]
pub(super) struct Space {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) u: Units,
    pub(super) vb: ViewBox,
    pub(super) stretch: Stretch,
}

impl Space {
    pub(super) fn size(&self, axis: Axis) -> f64 {
        if axis == Axis::X { self.w } else { self.h }
    }

    pub(super) fn unit(&self, axis: Axis) -> Option<&'static str> {
        if axis == Axis::X { self.u.width } else { self.u.height }
    }

    pub(super) fn word(axis: Axis) -> &'static str {
        if axis == Axis::X { "Width" } else { "Height" }
    }

    /// The row that holds the side of the box along `axis`, as a formula names it, on a way that stretches.
    pub(super) fn row(&self, axis: Axis) -> Option<&'static str> {
        match axis {
            Axis::X => self.stretch.factor.0.map(|_| WIDTH_REF),
            Axis::Y => self.stretch.factor.1.map(|_| HEIGHT_REF),
        }
    }

    /// The left (the top) of the box along `axis`: the view box's.
    fn origin(&self, axis: Axis) -> f64 {
        if axis == Axis::X { self.vb.left } else { self.vb.top }
    }

    /// The width (the height) of the view box.
    pub(super) fn view(&self, axis: Axis) -> f64 {
        if axis == Axis::X { self.vb.width } else { self.vb.height }
    }

    /// The width (the height) of the box of the path: the view box's, as many times as the way stretches.
    pub(super) fn extent(&self, axis: Axis) -> f64 {
        let factor = if axis == Axis::X { self.stretch.factor.0 } else { self.stretch.factor.1 };
        self.view(axis) * factor.unwrap_or(1.0)
    }

    /// [`Space::extent`] as a formula writes it: the number, or the row that holds it.
    pub(super) fn extent_text(&self, axis: Axis) -> String {
        self.row(axis).map_or_else(|| cells::number(self.view(axis)).text().to_owned(), str::to_owned)
    }

    /// The share of the frame a view-box value on `axis` is (y flipped).
    pub(super) fn share(&self, axis: Axis, v: f64) -> f64 {
        let part = (v - self.origin(axis)) / self.extent(axis);
        if axis == Axis::X { part } else { 1.0 - part }
    }

    /// The expression for the share of a quantity with expression `e` (`(<E>-<L>)/<VW>` and `1-(<E>-<T>)/<VH>`).
    pub(super) fn share_text(&self, axis: Axis, e: &str) -> String {
        let origin = self.origin(axis);
        let inner = if origin == 0.0 { e.to_owned() } else { format!("{e}-{}", cells::number(origin).text()) };
        let part = format!("{}/{}", paren(&inner), self.extent_text(axis));
        if axis == Axis::X { part } else { format!("1-{part}") }
    }

    /// `q` as the cells of `axis` read it. On a way that stretches a side of the box is a row, so a number is written out in the formula of its cell, which then follows the frame, unless it is
    /// on the near side (no share in any frame), and the far side of a box that begins at 0 is the whole of the frame in any frame.
    pub(super) fn follows<'q>(&self, axis: Axis, q: &'q Q) -> Cow<'q, Q> {
        let Some(row) = self.row(axis) else { return Cow::Borrowed(q) };
        let origin = self.origin(axis);
        match &q.e {
            None if q.v != origin => Cow::Owned(Q { e: Some(cells::number(q.v).text().to_owned()), ..q.clone() }),
            Some(e) if e == row && origin == 0.0 => Cow::Owned(Q { e: None, ..q.clone() }),
            _ => Cow::Borrowed(q),
        }
    }

    /// A number that a path, a text area or a glue point writes as a whole number equal to the width (the height) of the view box, within a millionth of it, on a way that stretches: the far side of the box (item 3).
    pub(super) fn far_literal(&self, axis: Option<Axis>, token: &str) -> Option<Q> {
        let axis = axis?;
        let row = self.row(axis)?;
        let digits = token.strip_prefix('+').unwrap_or(token);
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let view = self.view(axis);
        let value = digits.parse::<f64>().ok()?;
        if (value - view).abs() > 1e-6 * view.abs() {
            return None;
        }
        Some(Q { v: self.extent(axis), e: Some(row.to_owned()), err: None })
    }

    /// `right` (`bottom`) as a handle's position names it.
    pub(super) fn far_side(&self, axis: Axis) -> Q {
        let (v, text) = match axis {
            Axis::X => (self.stretch.right(&self.vb), self.stretch.right_text(&self.vb)),
            Axis::Y => (self.stretch.bottom(&self.vb), self.stretch.bottom_text(&self.vb)),
        };
        Q { v, e: self.row(axis).map(|_| text.0), err: None }
    }
}
