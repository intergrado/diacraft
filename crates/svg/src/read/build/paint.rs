//! The look cells of a shape: its fill and its line, with their gradients.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Section, Sheet};
use kurbo::{Point, Vec2};

use super::cells::{angle, colour, length, number, put, row};
use super::{Builder, Pose};
use crate::read::error::NoteKind;
use crate::read::scene::{Colour, Ink, Paint};
use crate::read::values::PX_PER_IN;

/// The most stops a shape's gradient holds.
const SHAPE_STOPS: usize = 10;

/// The colour at `t` of stops sorted by position: held beyond the ends, blended between.
fn at(stops: &[(f64, Colour)], t: f64) -> Colour {
    let first = stops.first().map_or(Colour { rgb: Rgba::BLACK, trans: 1.0 }, |s| s.1);
    let mut before = (f64::NEG_INFINITY, first);
    for &(position, c) in stops {
        if position >= t {
            let span = position - before.0;
            if !(span.is_finite() && span > 0.0) {
                return c;
            }
            let k = ((t - before.0) / span).clamp(0.0, 1.0);
            let mix = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * k).round().clamp(0.0, 255.0) as u8;
            let (a, b) = (before.1.rgb, c.rgb);
            return Colour {
                rgb: Rgba { r: mix(a.r, b.r), g: mix(a.g, b.g), b: mix(a.b, b.b), a: 255 },
                trans: before.1.trans + (c.trans - before.1.trans) * k,
            };
        }
        before = (position, c);
    }
    before.1
}

/// What a gradient is on a shape: its stops laid over the frame, its direction type and its angle.
struct Laid {
    dir: u8,
    angle: f64,
    stops: Vec<(f64, Colour)>,
}

/// A linear gradient of the viewport laid over the frame `pose`. The renderer lays the gradient out in the unit square before stretching it to the box.
fn linear(builder: &mut Builder<'_>, normal: Vec2, offset: f64, stops: &[(f64, Colour)], pose: Pose) -> Option<Laid> {
    // The direction of growth on the page, in inches: the share is n · P + k there too.
    let n = Vec2::new(normal.x * PX_PER_IN, -normal.y * PX_PER_IN);
    let steep = n.hypot();
    if !(steep.is_finite() && steep > 0.0) {
        return None;
    }
    let inverse = builder.to_page.inverse();
    let middle: Point = inverse * pose.pin;
    let at_middle = normal.dot(middle.to_vec2()) + offset;
    let (s, c) = (-pose.angle).sin_cos();
    // The change in the SVG gradient's share across each side, in the shape's frame. Its angle grows clockwise.
    let across = (c * n.x - s * n.y) * pose.width;
    let down = -(s * n.x + c * n.y) * pose.height;
    let a = down.atan2(across);
    let rate = across.hypot(down);
    if !(rate.is_finite() && rate > 0.0) {
        return None;
    }
    // A corner of the unit square may lie past the range 0 to 1 a stop can have. Fit the visible stops into that range
    // only as far as needed to keep both end colours.
    let span = across.abs() + down.abs();
    let needed = stops.iter().map(|(p, _)| 2.0 * (p - at_middle).abs()).fold(rate, f64::max);
    let extent = needed.min(span);
    if extent > rate * (1.0 + 1.0e-9) {
        builder.note(NoteKind::LinearGradient);
    }
    // A stop that is at an end but for rounding is at that end, so that it is not kept beside the end's own stop.
    let snap = |t: f64| {
        if t.abs() < 1.0e-9 {
            0.0
        } else if (t - 1.0).abs() < 1.0e-9 {
            1.0
        } else {
            t
        }
    };
    let moved: Vec<(f64, Colour)> = stops.iter().map(|&(p, col)| (snap((p - at_middle) / extent + 0.5), col)).collect();
    let mut inside: Vec<(f64, Colour)> = moved.iter().copied().filter(|s| s.0 > 0.0 && s.0 < 1.0).collect();
    if inside.len() + 2 > SHAPE_STOPS {
        builder.note(NoteKind::GradientStops);
        let n = inside.len();
        inside = (0..SHAPE_STOPS - 2).filter_map(|i| inside.get(i * (n - 1) / (SHAPE_STOPS - 3)).copied()).collect();
    }
    let mut out = vec![(0.0, at(&moved, 0.0))];
    out.extend(inside);
    out.push((1.0, at(&moved, 1.0)));
    Some(Laid { dir: 0, angle: a, stops: out })
}

fn lay(builder: &mut Builder<'_>, ink: &Ink, pose: Pose) -> Option<Laid> {
    match ink {
        Ink::Solid(_) => None,
        Ink::Linear { normal, offset, stops } => linear(builder, *normal, *offset, stops, pose),
        Ink::Radial { stops } => {
            let mut stops = stops.to_vec();
            if stops.len() > SHAPE_STOPS {
                builder.note(NoteKind::GradientStops);
                let last = stops.len() - 1;
                stops = (0..SHAPE_STOPS).filter_map(|i| stops.get(i * last / (SHAPE_STOPS - 1)).copied()).collect();
            }
            Some(Laid { dir: 3, angle: 0.0, stops })
        }
    }
}

/// The single colour an ink is where it cannot be a gradient: its first.
fn flat(ink: &Ink) -> Colour {
    match ink {
        Ink::Solid(c) => *c,
        Ink::Linear { stops, .. } | Ink::Radial { stops } => stops.first().map_or(Colour { rgb: Rgba::BLACK, trans: 0.0 }, |s| s.1),
    }
}

fn gradient_rows(sheet: &mut Sheet, name: &str, stops: &[(f64, Colour)]) {
    let mut section = Section::new(name, None);
    for (ix, (position, c)) in (0u32..).zip(stops.iter()) {
        section.rows.push(row(
            ix,
            None,
            vec![("GradientStopColor", colour(c.rgb)), ("GradientStopColorTrans", number(c.trans)), ("GradientStopPosition", number(*position))],
        ));
    }
    sheet.sections.push(Arc::new(section));
}

/// The cells of the fill, with a gradient when there is one.
fn fill(builder: &mut Builder<'_>, sheet: &mut Sheet, ink: Option<&Ink>, pose: Pose) {
    let Some(ink) = ink else {
        put(&mut sheet.cells, "FillPattern", number(0.0));
        put(&mut sheet.cells, "FillGradientEnabled", number(0.0));
        return;
    };
    let laid = lay(builder, ink, pose);
    let first = flat(ink);
    put(&mut sheet.cells, "FillPattern", number(1.0));
    put(&mut sheet.cells, "FillForegnd", colour(first.rgb));
    put(&mut sheet.cells, "FillForegndTrans", number(first.trans));
    put(&mut sheet.cells, "FillBkgnd", colour(Rgba::WHITE));
    put(&mut sheet.cells, "FillBkgndTrans", number(0.0));
    put(&mut sheet.cells, "FillGradientEnabled", number(if laid.is_some() { 1.0 } else { 0.0 }));
    if let Some(laid) = laid {
        put(&mut sheet.cells, "FillGradientDir", number(f64::from(laid.dir)));
        put(&mut sheet.cells, "FillGradientAngle", angle(laid.angle));
        put(&mut sheet.cells, "RotateGradientWithShape", number(1.0));
        gradient_rows(sheet, "FillGradient", &laid.stops);
    }
}

/// The cells of the line.
fn line(builder: &mut Builder<'_>, sheet: &mut Sheet, paint: &Paint, pose: Pose) {
    put(&mut sheet.cells, "LineGradientEnabled", number(0.0));
    put(&mut sheet.cells, "BeginArrow", number(0.0));
    put(&mut sheet.cells, "EndArrow", number(0.0));
    put(&mut sheet.cells, "Rounding", length(0.0));
    let Some(line) = &paint.line else {
        put(&mut sheet.cells, "LinePattern", number(0.0));
        return;
    };
    let first = flat(&line.ink);
    put(&mut sheet.cells, "LinePattern", number(f64::from(line.pattern)));
    put(&mut sheet.cells, "LineColor", colour(first.rgb));
    put(&mut sheet.cells, "LineColorTrans", number(first.trans));
    put(&mut sheet.cells, "LineWeight", length(line.width / PX_PER_IN));
    put(&mut sheet.cells, "LineCap", number(f64::from(line.cap)));
    if let Some(laid) = lay(builder, &line.ink, pose) {
        put(&mut sheet.cells, "LineGradientEnabled", number(1.0));
        put(&mut sheet.cells, "LineGradientDir", number(f64::from(laid.dir)));
        put(&mut sheet.cells, "LineGradientAngle", angle(laid.angle));
        gradient_rows(sheet, "LineGradient", &laid.stops);
    }
}

/// The fill, the line and no shadow.
pub(super) fn write(builder: &mut Builder<'_>, sheet: &mut Sheet, paint: &Paint, pose: Pose) {
    fill(builder, sheet, paint.fill.as_ref(), pose);
    line(builder, sheet, paint, pose);
    put(&mut sheet.cells, "ShdwPattern", number(0.0));
}
