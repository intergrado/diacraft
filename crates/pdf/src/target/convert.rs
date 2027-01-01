//! The numbers, colours and matrices of a drawing as the writer takes them.

use craft_pdf::write::backend as krilla;
use diacraft_color::Rgba;
use krilla::color::rgb;
use krilla::geom::Transform;
use krilla::num::NormalizedF32;
use kurbo::Affine;

use super::MAX_COORD;

#[expect(clippy::cast_possible_truncation, reason = "matrix entries are finite with magnitude at most 1e9 after in_range")]
pub(super) fn xf(a: Affine) -> Transform {
    let c = a.as_coeffs();
    Transform::from_row(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32, c[4] as f32, c[5] as f32)
}

pub(super) fn unit(v: f32) -> NormalizedF32 {
    NormalizedF32::new(if v.is_finite() { v.clamp(0.0, 1.0) } else { 1.0 }).unwrap_or(NormalizedF32::ONE)
}

pub(super) fn rgb_of(c: Rgba) -> krilla::color::Color {
    rgb::Color::new(c.r, c.g, c.b).into()
}

pub(super) fn opacity_of(c: Rgba) -> NormalizedF32 {
    unit(f32::from(c.a) / 255.0)
}

pub(super) fn in_range(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite() && v.abs() <= MAX_COORD)
}
