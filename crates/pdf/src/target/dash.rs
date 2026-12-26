//! The dash of a stroke as the PDF writer takes it.

use craft_pdf::write::backend::paint::StrokeDash;

/// The dash of a stroke in points, if it has a usable one: the entries are finite and not negative and they add up to something. An odd
/// number of entries is repeated, as SVG reads it (so every line has the same dash whatever reads it).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a dash entry and offset are a capped stroke width times the scale, far inside f32; any past it becomes infinite and is refused below"
)]
pub(super) fn dash_of(stroke: &kurbo::Stroke, k: f64) -> Option<StrokeDash> {
    let mut array: Vec<f32> = stroke.dash_pattern.iter().map(|d| (d * k) as f32).collect();
    if array.is_empty() || array.len() > 64 {
        return None;
    }
    if array.len() % 2 == 1 {
        array.extend_from_within(..);
    }
    let sum: f32 = array.iter().sum();
    let usable = array.iter().all(|d| d.is_finite() && *d >= 0.0) && sum.is_finite() && sum > 0.0;
    let offset = (stroke.dash_offset * k) as f32;
    usable.then_some(StrokeDash { array, offset: if offset.is_finite() { offset } else { 0.0 } })
}
