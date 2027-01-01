//! The look cells of a shape: its fill and its line, with their gradients.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, Row, Section, Sheet};
use kurbo::{Point, Vec2};

use super::cells::colour;
use super::{Builder, Pose};
use crate::read::error::NoteKind;
use crate::read::scene::{Colour, Ink, Paint};
use crate::read::values::PX_PER_IN;

/// The most stops a shape's gradient holds.
const SHAPE_STOPS: usize = 10;

/// How near two places of a gradient are the same but for rounding. A file that gives a shape's outline in thousandths of a pixel, as the
/// program's own does, puts the ends of its gradient that far off on a shape of a millimetre; on one of ten inches it is a fifth of a pixel.
const SAME_PLACE: f64 = 2.0e-4;

/// What a gradient is on a shape: its stops laid over the frame, its direction type and its angle.
struct Laid {
    dir: u8,
    angle: f64,
    stops: Vec<(f64, Colour)>,
}

/// The side of a place whose colour is asked for: the two differ at a hard change of colour.
#[derive(Clone, Copy)]
enum Side {
    Before,
    After,
}

/// The colour on one side of `t` of stops sorted by position: held beyond the ends, blended between.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "each blended channel is clamped to 0 to 255 after rounding")]
fn at(stops: &[(f64, Colour)], t: f64, side: Side) -> Colour {
    let first = stops.first().map_or(Colour { rgb: Rgba::BLACK, trans: 1.0 }, |s| s.1);
    let mut before = (f64::NEG_INFINITY, first);
    for &(position, c) in stops {
        let reached = match side {
            Side::Before => position >= t,
            Side::After => position > t,
        };
        if reached {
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

/// The colour of `stops` at `t`, held beyond the ends and blended between; at a hard change it is the colour before it.
pub(crate) fn colour_on(stops: &[(f64, Colour)], t: f64) -> Colour {
    at(stops, t, Side::Before)
}

/// How far from the place `middle` the colours of `stops` change, up to `corner`, which is how far the corners of the box are: what lies past
/// them is not seen.
fn changing(stops: &[(f64, Colour)], middle: f64, corner: f64) -> f64 {
    let seen = corner * (1.0 - SAME_PLACE);
    stops
        .windows(2)
        .filter_map(|pair| match pair {
            [a, b] if a.1 != b.1 && a.0 - middle < seen && b.0 - middle > -seen => Some((a.0 - middle).abs().max((b.0 - middle).abs())),
            _ => None,
        })
        .fold(0.0, f64::max)
        .min(corner)
}

/// `stops` cut to the places 0 to 1 a shape's gradient has. At a hard change of colour at an end the inside of the box has the inner colour,
/// and the corner past that end, where the box has `corners` there, the outer.
fn cut(builder: &mut Builder<'_>, stops: &[(f64, Colour)], corners: bool) -> Vec<(f64, Colour)> {
    let (start, end) = (at(stops, 0.0, Side::After), at(stops, 1.0, Side::Before));
    let mut starts = vec![(0.0, start)];
    let mut ends = vec![(1.0, end)];
    if corners {
        let (below, above) = (at(stops, 0.0, Side::Before), at(stops, 1.0, Side::After));
        if below != start {
            starts.insert(0, (0.0, below));
        }
        if above != end {
            ends.push((1.0, above));
        }
    }
    let mut inside: Vec<(f64, Colour)> = stops.iter().copied().filter(|s| s.0 > 0.0 && s.0 < 1.0).collect();
    // From six to eight: each end has one stop or two.
    let room = SHAPE_STOPS - starts.len() - ends.len();
    if inside.len() > room {
        builder.note(NoteKind::GradientStops);
        let last = inside.len() - 1;
        inside = (0..room).filter_map(|i| inside.get(i * last / (room - 1)).copied()).collect();
    }
    starts.into_iter().chain(inside).chain(ends).collect()
}

/// A linear gradient of the viewport laid over the frame `pose`. A shape's gradient is laid out in the unit box of the shape, which is then
/// stretched to the frame, so the direction and the places of the stops are those the picture's gradient has in that box. A stop's place is
/// from 0 to 1, and the corners of a box across a slanted gradient lie past them: where the colours still change there, the stops move together.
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
    let local = Vec2::new(c * n.x - s * n.y, s * n.x + c * n.y);
    // What the share grows by over the box's width and over its height.
    let across = Vec2::new(pose.width * local.x, pose.height * local.y);
    let rate = across.hypot();
    if !(rate.is_finite() && rate > 0.0) {
        return None;
    }
    // The shape's angle grows clockwise: its direction is (cos a, -sin a).
    let a = (-across.y).atan2(across.x);
    // A corner of the unit square may lie past the range 0 to 1 a stop can have. Fit the visible stops into that range
    // only as far as needed to keep both end colours. A level or upright gradient has no such corner: it is cut.
    let span = across.x.abs() + across.y.abs();
    let needed = 2.0 * changing(stops, at_middle, 0.5 * span);
    let fitted = needed > rate * (1.0 + 2.0 * SAME_PLACE);
    if fitted {
        builder.note(NoteKind::LinearGradient);
    }
    let extent = if fitted { needed } else { rate };
    // A stop that is at an end but for rounding is at that end, so that it is not kept beside the end's own stop.
    let snap = |t: f64| {
        if t.abs() < SAME_PLACE {
            0.0
        } else if (t - 1.0).abs() < SAME_PLACE {
            1.0
        } else {
            t
        }
    };
    let moved: Vec<(f64, Colour)> = stops.iter().map(|&(p, col)| (snap((p - at_middle) / extent + 0.5), col)).collect();
    Some(Laid { dir: 0, angle: a, stops: cut(builder, &moved, span > extent * (1.0 + SAME_PLACE)) })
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
        section.rows.push(Row::indexed(
            ix,
            None,
            vec![
                ("GradientStopColor", colour(c.rgb)),
                ("GradientStopColorTrans", Cell::number(c.trans)),
                ("GradientStopPosition", Cell::number(*position)),
            ],
        ));
    }
    sheet.sections.push(Arc::new(section));
}

/// The cells of the fill, with a gradient when there is one.
fn fill(builder: &mut Builder<'_>, sheet: &mut Sheet, ink: Option<&Ink>, pose: Pose) {
    let Some(ink) = ink else {
        sheet.cells.put("FillPattern", Cell::number(0.0));
        sheet.cells.put("FillGradientEnabled", Cell::number(0.0));
        return;
    };
    let laid = lay(builder, ink, pose);
    let first = flat(ink);
    sheet.cells.put("FillPattern", Cell::number(1.0));
    sheet.cells.put("FillForegnd", colour(first.rgb));
    sheet.cells.put("FillForegndTrans", Cell::number(first.trans));
    sheet.cells.put("FillBkgnd", colour(Rgba::WHITE));
    sheet.cells.put("FillBkgndTrans", Cell::number(0.0));
    sheet.cells.put("FillGradientEnabled", Cell::number(if laid.is_some() { 1.0 } else { 0.0 }));
    if let Some(laid) = laid {
        sheet.cells.put("FillGradientDir", Cell::number(f64::from(laid.dir)));
        sheet.cells.put("FillGradientAngle", Cell::angle(laid.angle));
        sheet.cells.put("RotateGradientWithShape", Cell::number(1.0));
        gradient_rows(sheet, "FillGradient", &laid.stops);
    }
}

/// The cells of the line.
fn line(builder: &mut Builder<'_>, sheet: &mut Sheet, paint: &Paint, pose: Pose) {
    sheet.cells.put("LineGradientEnabled", Cell::number(0.0));
    sheet.cells.put("BeginArrow", Cell::number(0.0));
    sheet.cells.put("EndArrow", Cell::number(0.0));
    sheet.cells.put("Rounding", Cell::inches(0.0));
    let Some(line) = &paint.line else {
        sheet.cells.put("LinePattern", Cell::number(0.0));
        return;
    };
    let first = flat(&line.ink);
    sheet.cells.put("LinePattern", Cell::number(f64::from(line.pattern)));
    sheet.cells.put("LineColor", colour(first.rgb));
    sheet.cells.put("LineColorTrans", Cell::number(first.trans));
    sheet.cells.put("LineWeight", Cell::inches(line.width / PX_PER_IN));
    sheet.cells.put("LineCap", Cell::number(f64::from(line.cap)));
    if let Some(laid) = lay(builder, &line.ink, pose) {
        sheet.cells.put("LineGradientEnabled", Cell::number(1.0));
        sheet.cells.put("LineGradientDir", Cell::number(f64::from(laid.dir)));
        sheet.cells.put("LineGradientAngle", Cell::angle(laid.angle));
        gradient_rows(sheet, "LineGradient", &laid.stops);
    }
}

/// The fill, the line and no shadow.
pub(super) fn write(builder: &mut Builder<'_>, sheet: &mut Sheet, paint: &Paint, pose: Pose) {
    fill(builder, sheet, paint.fill.as_ref(), pose);
    line(builder, sheet, paint, pose);
    sheet.cells.put("ShdwPattern", Cell::number(0.0));
}
