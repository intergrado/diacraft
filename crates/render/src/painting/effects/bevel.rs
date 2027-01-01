//! What a bevel and a 3-D solid are drawn with: the profile of each bevel type, as the solid builder
//! takes it, and the light on each face.
//!
//! A bevel's profile is DiaCraft's own cross-section from `diacraft_doc::bevel::profile`, turned round for `craft-effects` (`crate_profile`).
//! The light and the material ([`Shading`]) count with a bevel type or a 3-D turn. A flat shape with neither, and a bevel whose
//! cells are 0, are lit with the Three Point rig on Matte (`Shading::stand_in`). A number the tables do not have is drawn the same way, and
//! said (`left_out`).

mod light;
mod shading;

pub(crate) use light::Light;
pub(crate) use shading::Shading;

use craft_effects::{Bevel, BevelProfile, BevelShape};
use diacraft_color::Rgba;
use diacraft_doc::SheetRef;
use diacraft_doc::bevel as table;

use crate::cells::read::Cx;
use crate::cells::style::FillLook;

/// The points of an inch: a bevel is built in points.
pub(crate) const POINTS: f64 = 72.0;

/// The deepest extrusion and the highest and widest bevel read, 1584 points in inches (the range of the cells).
pub(crate) const MAX_LENGTH: f64 = 1584.0 / 72.0;

/// The pen a wireframe's edges are stroked with, in paper inches: 0.75 points.
pub(crate) const WIRE_PEN: f64 = 0.75 / 72.0;

/// The step a `BevelProfile` holds its shares to.
const SHARE: f64 = 1.0 / 32_768.0;

/// One bevel of a solid, read from its cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Edge {
    /// How high the bevel stands, in paper inches. It counts in the solid's depth whether or not a bevel is drawn.
    pub height: f64,
    /// The bevel to draw, in points: with a width and a height above 0.
    pub bevel: Option<Bevel>,
}

/// The bevel whose type, width and height are the cells `names` of the shape at `at`, or `None` when its type is 0.
pub(crate) fn edge(cx: &Cx<'_, '_>, at: &SheetRef, names: (&str, &str, &str)) -> Option<Edge> {
    let (kind, width, height) = names;
    let kind = bevel_type(cx.num(at, kind));
    if kind == 0 {
        return None;
    }
    let length = |name: &str| cx.num(at, name).clamp(0.0, MAX_LENGTH);
    let (width, height) = (length(width), length(height));
    let bevel = crate_profile(kind).filter(|_| width > 0.0 && height > 0.0).map(|profile| Bevel {
        shape: BevelShape::Custom(profile),
        width: width * POINTS,
        height: height * POINTS,
        repeat: 1,
        space: 0.0,
        inside: true,
        both_sides: false,
    });
    Some(Edge { height, bevel })
}

/// The bevel type a type cell's number `kind` is drawn as: the nearest whole number, and a type outside the cell's range at the range's end, 0 to [`table::PROFILES`]; 0 (no
/// bevel) for a number that is not one.
fn bevel_type(kind: f64) -> i64 {
    if kind.is_finite() { kind.round().clamp(0.0, table::PROFILES as f64) as i64 } else { 0 }
}

/// The profile of the type `kind` as `craft-effects` takes it: from the face's edge, (0, 0), to the side wall, (1, 1), each point a share of the width and of the height counted from the
/// face outward. The profile runs from the outer edge to the face, in shares counted from the outer edge and the foot, so it is read from its end and each share is taken from 1.
pub(crate) fn crate_profile(kind: i64) -> Option<BevelProfile> {
    let points = table::profile(kind)?;
    let turned: Vec<(f64, f64)> = points.iter().rev().map(|&(a, u)| ((1.0 - a).clamp(0.0, 1.0), (1.0 - u).clamp(0.0, 1.0))).collect();
    BevelProfile::new(&turned)
}

/// `bevel` where a line `off` points wide outside the outline it slopes in from was left off that outline: its width counts from the outer edge of the line, so the first `off` points of its
/// cross-section lie outside the outline and are cut away. What is left is `off` narrower, and stands on its foot at the cut: it is lower by what was cut, so the slopes stay what they were. A
/// line as wide as the bevel or wider, and a cut at a flat top, leave no band: a bevel of no width and no height.
pub(crate) fn under_line(bevel: Bevel, off: f64) -> Bevel {
    let BevelShape::Custom(profile) = bevel.shape else { return bevel };
    if off.is_nan() || off <= 0.0 {
        return bevel;
    }
    let left = 1.0 - off / bevel.width;
    match cut(&profile, left) {
        Some((profile, rise)) => Bevel { shape: BevelShape::Custom(profile), width: bevel.width * left, height: bevel.height * rise, ..bevel },
        None => Bevel { width: 0.0, height: 0.0, ..bevel },
    }
}

/// The part of `profile` from the face's edge to the share `end` of its width, stretched to fill a profile of its own, and the share of the height it still needs: the depth of the foot at
/// `end`. Nothing goes below the foot, so a groove that would is level at it. `None` where the foot is at the face.
fn cut(profile: &BevelProfile, end: f64) -> Option<(BevelProfile, f64)> {
    if end.is_nan() || end <= 0.0 {
        return None;
    }
    let points: Vec<(f64, f64)> = profile.points().collect();
    // A profile holds its shares to so much, so a point this near the cut is the cut itself.
    let mut kept: Vec<(f64, f64)> = points.iter().copied().take_while(|p| p.0 < end - SHARE).collect();
    // The points on either side of the cut: the last kept and the first beyond it.
    let (before, after) = (*kept.last()?, *points.get(kept.len())?);
    let foot = before.1 + (after.1 - before.1) * (end - before.0) / (after.0 - before.0);
    if foot <= 0.0 {
        return None;
    }
    kept.push((end, foot));
    Some((BevelProfile::new(&stretched(&kept, foot))?, foot))
}

/// The points of a profile cut at its last one, whose depth is `foot`, made to fill a profile of their own. A piece that goes below the foot begins to be level where it crosses it.
fn stretched(kept: &[(f64, f64)], foot: f64) -> Vec<(f64, f64)> {
    let end = kept.last().map_or(1.0, |last| last.0);
    let mut level: Vec<(f64, f64)> = Vec::new();
    let mut last: Option<(f64, f64)> = None;
    for &(x, y) in kept {
        if let Some((px, py)) = last
            && (py - foot) * (y - foot) < 0.0
        {
            level.push((px + (x - px) * (foot - py) / (y - py), foot));
        }
        level.push((x, y.min(foot)));
        last = Some((x, y));
    }
    level.into_iter().map(|(x, y)| (x / end, y / foot)).collect()
}

/// The number a lighting or a material cell holds: its whole number nearest, 0 for what is no number.
fn table_number(value: f64) -> i64 {
    // The cast holds a number past an `i64` at its end, which no table has.
    if value.is_finite() { value.round() as i64 } else { 0 }
}

/// What of the light and the material of the bevels of the shape at `at` is not drawn as its cells say: a number the tables do not have, which is drawn as 0 is.
pub(crate) fn left_out(cx: &Cx<'_, '_>, at: &SheetRef) -> Option<&'static str> {
    let known = |name: &str, has: fn(i64) -> bool| {
        let number = table_number(cx.num(at, name));
        number == 0 || has(number)
    };
    (!(known("BevelLightingType", |n| table::rig(n).is_some()) && known("BevelMaterialType", |n| table::material(n).is_some())))
        .then_some("a bevel lit by a light or a material of a number there is none of, which is drawn with the Three Point light and Matte")
}

/// What lies over a picture on a lit face, whose own colours cannot be lit one by one: black where the light is dimmer than the picture, white where it is brighter, `None` where it is
/// neither.
pub(crate) fn veil(light: Light) -> Option<Rgba> {
    let (colour, strength) = if light.share < 1.0 { (Rgba::BLACK, 1.0 - light.share) } else { (Rgba::WHITE, light.share - 1.0) };
    let alpha = if strength.is_nan() { 0 } else { (strength.clamp(0.0, 1.0) * 255.0).round() as u8 };
    (alpha > 0).then_some(Rgba { a: alpha, ..colour })
}

/// The colour a bevel's faces are made of: the shape's own, or the middle of a gradient's stops. `None` for a shape with no fill, whose bevel has nothing to show.
pub(crate) fn base_colour(fill: &FillLook) -> Option<Rgba> {
    let opaque = |colour: Rgba| (colour.a > 0).then_some(colour);
    match fill {
        FillLook::None => None,
        FillLook::Solid(colour) => opaque(*colour),
        FillLook::Pattern { fore, .. } | FillLook::Custom { fore, .. } => opaque(*fore),
        FillLook::Gradient(spec) => {
            let count = spec.stops.len();
            if count == 0 {
                return None;
            }
            let mean = |channel: fn(&Rgba) -> u8| spec.stops.iter().map(|stop| u32::from(channel(&stop.color))).sum::<u32>() / count as u32;
            let (r, g, b, a) = (mean(|c| c.r), mean(|c| c.g), mean(|c| c.b), mean(|c| c.a));
            opaque(Rgba {
                r: u8::try_from(r).unwrap_or(u8::MAX),
                g: u8::try_from(g).unwrap_or(u8::MAX),
                b: u8::try_from(b).unwrap_or(u8::MAX),
                a: u8::try_from(a).unwrap_or(u8::MAX),
            })
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/effects/bevel/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/render/src/painting/effects/bevel/kani_proofs.rs"]
mod kani_proofs;
