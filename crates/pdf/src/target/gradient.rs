//! A gradient of a drawing as Krilla draws it.

use craft_pdf::write::backend as krilla;
use diacraft_render::{Gradient, GradientKind};
use krilla::paint::{LinearGradient, RadialGradient, SpreadMethod, Stop};
use kurbo::Affine;

use super::{in_range, opacity_of, rgb_of, unit, xf};

/// A gradient as Krilla draws it, through `to_px` (its space to points).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a stop offset is clamped to 0 to 1, and the coordinates and radius are finite with magnitude at most 1e9 after in_range"
)]
pub(super) fn gradient_of(g: &Gradient, to_px: Affine) -> Option<krilla::paint::Paint> {
    let mut stops = Vec::with_capacity(g.stops.len());
    let mut last = 0.0f32;
    for s in &g.stops {
        // Offsets rise: a stop is never before the one that came first.
        last = (s.offset as f32).clamp(0.0, 1.0).max(last);
        stops.push(Stop { offset: unit(last), color: rgb_of(s.color), opacity: opacity_of(s.color) });
    }
    if stops.len() < 2 {
        return None;
    }
    let transform = xf(to_px);
    Some(match g.kind {
        GradientKind::Linear { start, end } => {
            let ok = in_range(&[start.x, start.y, end.x, end.y]);
            ok.then(|| {
                LinearGradient {
                    x1: start.x as f32,
                    y1: start.y as f32,
                    x2: end.x as f32,
                    y2: end.y as f32,
                    transform,
                    spread_method: SpreadMethod::Pad,
                    stops,
                    anti_alias: true,
                }
                .into()
            })?
        }
        GradientKind::Radial { center, radius } => {
            let ok = in_range(&[center.x, center.y, radius]) && radius > 0.0;
            ok.then(|| {
                RadialGradient {
                    fx: center.x as f32,
                    fy: center.y as f32,
                    fr: 0.0,
                    cx: center.x as f32,
                    cy: center.y as f32,
                    cr: radius as f32,
                    transform,
                    spread_method: SpreadMethod::Pad,
                    stops,
                    anti_alias: true,
                }
                .into()
            })?
        }
    })
}
