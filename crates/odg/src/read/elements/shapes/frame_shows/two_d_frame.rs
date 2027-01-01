//! The frame cells of a 2-D shape: the box its attributes give, under its `draw:transform`.

use diacraft_doc::Sheet;

use super::{put, take_len};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::geometry;
use crate::read::elements::shapes::{Bounds, Frame, Kindof, PageCx, Transform, frame_of, sheared_frame_of};
use crate::read::values::cells;
use crate::read::values::names::{Attrs, Ns};
use crate::read::values::units::{self, Length};

/// The frame of a 2-D shape: its cells, and its size.
pub(super) fn read_2d(
    r: &mut Reader,
    attrs: &mut Attrs<'_>,
    sheet: &mut Sheet,
    kind: Kindof,
    transform: Option<&Transform>,
    pcx: &PageCx,
) -> Result<(f64, f64, Bounds, bool, Option<geometry::Shear>), OdgError> {
    let mut x = take_len(r, attrs, Ns::Svg, "x");
    let mut y = take_len(r, attrs, Ns::Svg, "y");
    let mut w = take_len(r, attrs, Ns::Svg, "width");
    let mut h = take_len(r, attrs, Ns::Svg, "height");
    let mut centre_unit = None;
    // A circle or ellipse given by its centre: these win over the frame attributes.
    if matches!(kind, Kindof::Circle | Kindof::Ellipse) {
        let cx_ = attrs.peek(Ns::Svg, "cx").and_then(units::length);
        let cy_ = attrs.peek(Ns::Svg, "cy").and_then(units::length);
        let radii = if kind == Kindof::Circle {
            attrs.peek(Ns::Svg, "r").and_then(units::length).map(|r| (r, r))
        } else {
            match (attrs.peek(Ns::Svg, "rx").and_then(units::length), attrs.peek(Ns::Svg, "ry").and_then(units::length)) {
                (Some(a), Some(b)) => Some((a, b)),
                _ => None,
            }
        };
        if let (Some(ccx), Some(ccy), Some((rx, ry))) = (cx_, cy_, radii) {
            for local in ["cx", "cy", "r", "rx", "ry"] {
                attrs.take(Ns::Svg, local);
            }
            centre_unit = Some(ccx.unit);
            x = Some(Length { inches: ccx.inches - rx.inches, unit: ccx.unit });
            y = Some(Length { inches: ccy.inches - ry.inches, unit: ccy.unit });
            w = Some(Length { inches: 2.0 * rx.inches, unit: rx.unit });
            h = Some(Length { inches: 2.0 * ry.inches, unit: ry.unit });
        }
    }
    let (xi, yi) = (x.map_or(0.0, |l| l.inches), y.map_or(0.0, |l| l.inches));
    let (wi, hi) = (w.map_or(0.0, |l| l.inches.max(0.0)), h.map_or(0.0, |l| l.inches.max(0.0)));
    let (frame, sheared, shear) = frame_and_shear(r, kind, (xi, yi, wi, hi), transform);
    let width_unit = w.and_then(|l| l.unit.word());
    let height_unit = h.and_then(|l| l.unit.word());
    let pin_unit = match centre_unit.or(x.map(|l| l.unit)).or(transform.and_then(|t| t.translate_unit)).or(w.map(|l| l.unit)) {
        Some(u) => u.word(),
        None => None,
    };
    put(r, sheet, "Width", cells::length(frame.width, width_unit))?;
    put(r, sheet, "Height", cells::length(frame.height, height_unit))?;
    let locx = r.forms.cell("Width*0.5", frame.width * 0.5, width_unit);
    let locy = r.forms.cell("Height*0.5", frame.height * 0.5, height_unit);
    put(r, sheet, "LocPinX", locx)?;
    put(r, sheet, "LocPinY", locy)?;
    put(r, sheet, "PinX", cells::length(frame.pin.0, pin_unit))?;
    put(r, sheet, "PinY", cells::length(pcx.height - frame.pin.1, pin_unit))?;
    if frame.angle != 0.0 {
        put(r, sheet, "Angle", cells::angle(frame.angle))?;
    }
    if frame.flip_y {
        put(r, sheet, "FlipY", cells::plain(1.0))?;
    }
    let bounds = Bounds::of_frame((frame.pin.0, pcx.height - frame.pin.1), frame.width, frame.height, frame.angle);
    Ok((frame.width, frame.height, bounds, sheared, shear))
}

/// The frame of a 2-D shape whose attributes give the box (`x`, `y`, `w`, `h`), and whether a shear takes part. A path, a polygon or a polyline takes a shear into its outline ([`sheared_frame_of`]);
/// any other shape is read without it, with a warning.
fn frame_and_shear(
    r: &mut Reader,
    kind: Kindof,
    (x, y, w, h): (f64, f64, f64, f64),
    transform: Option<&Transform>,
) -> (Frame, bool, Option<geometry::Shear>) {
    if matches!(kind, Kindof::Path | Kindof::Polygon | Kindof::Polyline)
        && let Some((frame, shear)) = transform.and_then(|t| sheared_frame_of(x, y, w, h, t))
    {
        return (frame, true, Some(shear));
    }
    let (frame, sheared) = frame_of(x, y, w, h, transform);
    if sheared {
        r.warn("shear_left_out", || "a shape's transform shears it, which no cell holds; it is read without the shear".to_owned());
    }
    (frame, sheared, None)
}
