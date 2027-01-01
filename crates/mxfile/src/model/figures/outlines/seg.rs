//! A piece of a path, in shares of the frame, y down, or in lengths from its top-left corner, and the `Geometry` row it is written as.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Value, round9};

use super::{Box2, Spot, orient};
use crate::error::DrawioError;
use crate::model::figures::lengths::Len;
use crate::model::passes::kit::Forms;
use crate::style::Direction;

/// A piece of a path, in shares of the frame, y down, or in lengths from its top-left corner (the pieces of a [`Spot`]).
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    /// An arc of an ellipse from the pen to `to` through `via`, whose half-axes along the frame's x and y are `rx` of its width and `ry` of its height.
    Arc {
        to: (f64, f64),
        via: (f64, f64),
        rx: f64,
        ry: f64,
    },
    Ellipse(Disc),
    /// A cubic curve from the pen to `to`, pulled by the control points `c1` (from the pen) and `c2` (into `to`): a `RelCubBezTo`.
    Cubic {
        c1: (f64, f64),
        c2: (f64, f64),
        to: (f64, f64),
    },
    MoveAt(Spot),
    LineAt(Spot),
    /// A quadratic curve from the pen to `to`, pulled by the control point `c`, whose places are lengths: a `RelQuadBezTo`.
    QuadAt {
        c: Spot,
        to: Spot,
    },
    /// A cubic curve from the pen to `to`, pulled by the control points `c1` (from the pen) and `c2` (into `to`), whose places are lengths: a `RelCubBezTo`.
    CubicAt {
        c1: Spot,
        c2: Spot,
        to: Spot,
    },
    /// An arc of a circle from the pen to `to` through `via`: a rounded corner, whose radius is a length.
    CornerAt {
        via: Spot,
        to: Spot,
    },
    /// An arc of an ellipse from the pen to `to` through `via`, whose places are lengths and whose half-axes along the frame's x and y are the lengths `rx` and `ry`.
    ArcAt {
        to: Spot,
        via: Spot,
        rx: Len,
        ry: Len,
    },
    /// An ellipse by its centre and the ends of two of its half-axes, one along each side of the box.
    EllipseAt {
        centre: Spot,
        a: Spot,
        b: Spot,
    },
}

/// The disc a full ellipse row draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) enum Disc {
    /// The ellipse that fills the box, less `inset` px on each side.
    Fill { inset: f64 },
    /// A disc of `radius` px about the centre.
    Dot { radius: f64 },
}

impl Seg {
    /// The piece turned by `direction` and mirrored by `flip`, as [`orient`] turns a point.
    pub(super) fn oriented(&self, direction: Direction, flip: (bool, bool)) -> Seg {
        let turned = |p: (f64, f64)| orient(p, direction, flip);
        let spot = |p: &Spot| p.oriented(direction, flip);
        match *self {
            Seg::Move(x, y) => {
                let p = turned((x, y));
                Seg::Move(p.0, p.1)
            }
            Seg::Line(x, y) => {
                let p = turned((x, y));
                Seg::Line(p.0, p.1)
            }
            Seg::Arc { to, via, rx, ry } => Seg::Arc { to: turned(to), via: turned(via), rx, ry },
            Seg::Cubic { c1, c2, to } => Seg::Cubic { c1: turned(c1), c2: turned(c2), to: turned(to) },
            Seg::MoveAt(ref p) => Seg::MoveAt(spot(p)),
            Seg::LineAt(ref p) => Seg::LineAt(spot(p)),
            Seg::QuadAt { ref c, ref to } => Seg::QuadAt { c: spot(c), to: spot(to) },
            Seg::CubicAt { ref c1, ref c2, ref to } => Seg::CubicAt { c1: spot(c1), c2: spot(c2), to: spot(to) },
            Seg::CornerAt { ref via, ref to } => Seg::CornerAt { via: spot(via), to: spot(to) },
            Seg::ArcAt { ref to, ref via, ref rx, ref ry } => Seg::ArcAt { to: spot(to), via: spot(via), rx: rx.clone(), ry: ry.clone() },
            Seg::EllipseAt { ref centre, ref a, ref b } => Seg::EllipseAt { centre: spot(centre), a: spot(a), b: spot(b) },
            // A disc and an ellipse are the same turned and mirrored.
            Seg::Ellipse(disc) => Seg::Ellipse(disc),
        }
    }

    /// The row `ix` that draws the piece in the box `b`.
    pub(super) fn row(&self, forms: &mut Forms<'_>, ix: u32, b: Box2) -> Result<Arc<Row>, DrawioError> {
        // The model's y grows up: a share down is a share up from the bottom of what is left.
        let at = |forms: &mut Forms<'_>, (x, y): (f64, f64)| -> Result<_, DrawioError> {
            Ok((forms.share("Width", x, b.w)?, forms.share("Height", 1.0 - y, b.h)?))
        };
        match *self {
            Seg::Move(x, y) | Seg::Line(x, y) => {
                let (cx, cy) = at(forms, (x, y))?;
                Ok(Row::indexed(ix, Some(if matches!(self, Seg::Move(..)) { "MoveTo" } else { "LineTo" }), vec![("X", cx), ("Y", cy)]))
            }
            Seg::Arc { to, via, rx, ry } => {
                let (x, y) = at(forms, to)?;
                let (a, bb) = at(forms, via)?;
                let d = ratio(forms, rx, ry, b)?;
                Ok(Row::indexed(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", Cell::number(0.0)), ("D", d)]))
            }
            Seg::Ellipse(disc) => ellipse_row(forms, ix, disc, b),
            Seg::Cubic { c1, c2, to } => {
                // A relative row holds its points as shares of the box, y up: plain numbers, which a resize leaves as they are.
                let up = |(x, y): (f64, f64)| (Cell::number(round9(x)), Cell::number(round9(1.0 - y)));
                let ((x, y), (a, bb), (c, d)) = (up(to), up(c1), up(c2));
                Ok(Row::indexed(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
            }
            Seg::MoveAt(ref p) | Seg::LineAt(ref p) => {
                let (x, y) = p.cells(forms, b)?;
                Ok(Row::indexed(ix, Some(if matches!(self, Seg::MoveAt(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
            }
            Seg::QuadAt { ref c, ref to } => {
                let ((x, y), (a, bb)) = (to.shares(forms, b)?, c.shares(forms, b)?);
                Ok(Row::indexed(ix, Some("RelQuadBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb)]))
            }
            Seg::CubicAt { ref c1, ref c2, ref to } => {
                let ((x, y), (a, bb), (c, d)) = (to.shares(forms, b)?, c1.shares(forms, b)?, c2.shares(forms, b)?);
                Ok(Row::indexed(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
            }
            Seg::CornerAt { ref via, ref to } => {
                let ((x, y), (a, bb)) = (to.cells(forms, b)?, via.cells(forms, b)?);
                // A circle's axes are as long as each other in any box.
                let cells = vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", Cell::number(0.0)), ("D", Cell::number(1.0))];
                Ok(Row::indexed(ix, Some("EllipticalArcTo"), cells))
            }
            Seg::ArcAt { ref to, ref via, ref rx, ref ry } => {
                let ((x, y), (a, bb)) = (to.cells(forms, b)?, via.cells(forms, b)?);
                let d = len_ratio(forms, rx, ry, b)?;
                let cells = vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", Cell::number(0.0)), ("D", d)];
                Ok(Row::indexed(ix, Some("EllipticalArcTo"), cells))
            }
            Seg::EllipseAt { ref centre, a: ref along, b: ref across } => {
                let ((x, y), (a, bb), (c, d)) = (centre.cells(forms, b)?, along.cells(forms, b)?, across.cells(forms, b)?);
                Ok(Row::indexed(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
            }
        }
    }
}

/// The formula of a length of `inches` added to or taken off `base`.
fn plus(base: &str, inches: f64) -> String {
    if inches < 0.0 { format!("{base}-{}", Value::number9(-inches).text()) } else { format!("{base}+{}", Value::number9(inches).text()) }
}

/// The row of an ellipse: the centre and a point on the right and a point on top, as formulas of the box.
fn ellipse_row(forms: &mut Forms<'_>, ix: u32, disc: Disc, b: Box2) -> Result<Arc<Row>, DrawioError> {
    let (a, d) = match disc {
        Disc::Fill { inset } if inset <= 0.0 => (forms.share("Width", 1.0, b.w)?, forms.share("Height", 1.0, b.h)?),
        Disc::Fill { inset } => {
            let inset = inset / 100.0;
            (
                forms.length(&format!("Width-{}", Value::number9(inset).text()), b.w - inset)?,
                forms.length(&format!("Height-{}", Value::number9(inset).text()), b.h - inset)?,
            )
        }
        Disc::Dot { radius } => {
            let r = radius / 100.0;
            (forms.length(&plus("Width*0.5", r), b.w * 0.5 + r)?, forms.length(&plus("Height*0.5", r), b.h * 0.5 + r)?)
        }
    };
    Ok(Row::indexed(
        ix,
        Some("Ellipse"),
        vec![
            ("X", forms.share("Width", 0.5, b.w)?),
            ("Y", forms.share("Height", 0.5, b.h)?),
            ("A", a),
            ("B", forms.share("Height", 0.5, b.h)?),
            ("C", forms.share("Width", 0.5, b.w)?),
            ("D", d),
        ],
    ))
}

/// The ratio `D` of an arc whose half-axes are `rx` of the frame's width and `ry` of its height (the axis along `C`, here the box's x, over the other). In a frame turned a
/// quarter the axes have changed places, so the half-axis along the box's x is `ry` of `Width`, and the one along its y `rx` of `Height`. A formula of the two, so that the arc stays a
/// half-ellipse as the box is resized.
fn ratio(forms: &mut Forms<'_>, rx: f64, ry: f64, b: Box2) -> Result<Cell, DrawioError> {
    let (xs, ys) = if b.quarter { (ry, rx) } else { (rx, ry) };
    let (along_x, along_y) = (xs * b.w, ys * b.h);
    if along_y <= 0.0 || along_x <= 0.0 {
        return Ok(Cell::number(1.0));
    }
    let source = format!("(Width*{})/(Height*{})", Value::number9(xs).text(), Value::number9(ys).text());
    forms.formula(&source, along_x / along_y, None)
}

/// The ratio `D` of an arc whose half-axes are the lengths `rx` and `ry` along the frame's width and height, as [`ratio`] is for shares: the half-axis along the box's x over the one
/// along its y. In a frame turned a quarter the axes have changed places. A box of no height gives no axis to divide by, and the ratio is 1.
fn len_ratio(forms: &mut Forms<'_>, rx: &Len, ry: &Len, b: Box2) -> Result<Cell, DrawioError> {
    let (along_x, along_y) = if b.quarter { (ry, rx) } else { (rx, ry) };
    let (x, y) = (along_x.value(b.w, b.h), along_y.value(b.w, b.h));
    if x <= 0.0 || y <= 0.0 || !(x.is_finite() && y.is_finite()) {
        return Ok(Cell::number(1.0));
    }
    let source = format!("({})/({})", along_x.text(), along_y.text());
    forms.formula(&source, x / y, None)
}
