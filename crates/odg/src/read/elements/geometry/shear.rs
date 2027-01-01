//! The outline of a path, a polygon or a polyline that its transform shears (`skewX`, `skewY` or a shear inside `matrix`). A cell holds no shear, but `Geometry` holds the sheared
//! outline: the frame is the box of the sheared frame in the axes of the turn, and the rows are those of the frame taken through the shear.

use std::sync::Arc;

use diacraft_doc::{Sheet, Value};

use super::{ArcAxes, Row, Section, axes_of};

/// The most a frame leans: the offset of the second axis along the first, as a multiple of the lengths of the two (an angle within 0.006 degrees of a right one). Past it the frame has no box to draw in.
const MOST_LEAN: f64 = 1.0e4;

/// What takes the rows of a frame into the box of the sheared one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shear {
    /// The share of the box along x of the share (`sx`, `sy`) of the frame is `along * sx + across * (1 - sy) + start`; the share along y stays, as the shear runs along the turned x axis.
    along: f64,
    across: f64,
    start: f64,
    /// The size of the frame (inches), by which an arc's axes are read.
    pub(crate) size: (f64, f64),
    /// The frame's inches, y up, to the box's: the x of x, the x of y and the y of y (the y of x is 0).
    linear: (f64, f64, f64),
}

/// The box of a sheared frame, in the axes of its turn.
pub(crate) struct ShearedBox {
    pub width: f64,
    pub height: f64,
    /// Where the middle of the box stands from the image of the frame's top-left corner, along the box's own x and y (y down, before a flip).
    pub middle: (f64, f64),
}

impl Shear {
    /// The box of a frame of size `size` (inches) under a linear part whose first column has the length `col1` along the turned x axis, and whose second is (`k`, `s2`) in those axes. `None` where the
    /// figures make no box.
    pub(crate) fn of(size: (f64, f64), col1: f64, (k, s2): (f64, f64)) -> Option<(Shear, ShearedBox)> {
        let (w, h) = size;
        let width = col1 * w + (k * h).abs();
        let height = s2.abs() * h;
        let lean = col1 > 0.0 && k.abs() <= MOST_LEAN * (col1 + s2.abs());
        if !(lean && width.is_finite() && height.is_finite()) {
            return None;
        }
        let low = (k * h).min(0.0);
        let (along, across, start) = if width > 0.0 { (col1 * w / width, k * h / width, -low / width) } else { (1.0, 0.0, 0.0) };
        let shear = Shear { along, across, start, size, linear: (col1, -k, s2.abs()) };
        Some((shear, ShearedBox { width, height, middle: (low + width / 2.0, s2 * h / 2.0) }))
    }

    /// Takes every row of `sections` into the box.
    pub(crate) fn apply(&self, sections: &mut [Section]) {
        for row in sections.iter_mut().flat_map(|section| section.rows.iter_mut()) {
            match row {
                Row::RelMoveTo(x, y) | Row::RelLineTo(x, y) => *x = self.x(*x, *y),
                Row::RelCubBezTo { x, y, a, b, c, d } => {
                    *x = self.x(*x, *y);
                    *a = self.x(*a, *b);
                    *c = self.x(*c, *d);
                }
                Row::RelQuadBezTo { x, y, a, b } => {
                    *x = self.x(*x, *y);
                    *a = self.x(*a, *b);
                }
                Row::RelEllipticalArcTo { x, y, a, b, axes } => {
                    *x = self.x(*x, *y);
                    *a = self.x(*a, *b);
                    *axes = self.axes(*axes);
                }
            }
        }
    }

    fn x(&self, sx: f64, sy: f64) -> f64 {
        self.along * sx + self.across * (1.0 - sy) + self.start
    }

    /// The sheet with its `Geometry` rows as the points of the element have them, before the shear: [`Self::apply`] backwards, over the rows a path, a polygon or a polyline is written from (a
    /// move, a line, a cubic and a quadratic curve). A frame with no width holds every share at one place, and keeps its rows.
    pub(crate) fn unapply(&self, sheet: &Sheet) -> Sheet {
        let mut sheet = sheet.clone();
        if self.along == 0.0 {
            return sheet;
        }
        for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Geometry") {
            for row in Arc::make_mut(section).rows.iter_mut() {
                let points: &[(&str, &str)] = match row.row_type.as_deref() {
                    Some("RelMoveTo" | "RelLineTo") => &[("X", "Y")],
                    Some("RelCubBezTo") => &[("X", "Y"), ("A", "B"), ("C", "D")],
                    Some("RelQuadBezTo") => &[("X", "Y"), ("A", "B")],
                    _ => continue,
                };
                let row = Arc::make_mut(row);
                for &(x, y) in points {
                    let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
                    if let Some((at, sy)) = number(x).zip(number(y))
                        && let Some(cell) = row.cells.get_mut(x)
                    {
                        cell.value = Value::from_number((at - self.start - self.across * (1.0 - sy)) / self.along);
                    }
                }
            }
        }
        sheet
    }

    /// The axes of the ellipse that the one of an arc row becomes.
    fn axes(&self, axes: ArcAxes) -> ArcAxes {
        let (c0, d0) = match axes {
            ArcAxes::Upright { k } => (0.0, if self.size.1 > 0.0 { k * self.size.0 / self.size.1 } else { 0.0 }),
            ArcAxes::Turned { c0, d0 } => (c0, d0),
            ArcAxes::Values { d } => (0.0, d),
        };
        // The ellipse as the image of the unit circle: `d0` long along the axis turned `c0`, and 1 across it.
        let (sin, cos) = c0.sin_cos();
        let (m11, m12, m21, m22) = (cos * d0, -sin, sin * d0, cos);
        let (xx, xy, yy) = self.linear;
        let (c0, d0) = axes_of(xx * m11 + xy * m21, xx * m12 + xy * m22, yy * m21, yy * m22);
        ArcAxes::Turned { c0, d0 }
    }
}
