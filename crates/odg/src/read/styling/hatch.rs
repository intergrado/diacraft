//! **The stand-in of a `draw:hatch`** of another program: the DiaCraft fill pattern nearest to it, by its kind (single lines or a cross), then the direction of its lines
//! (`draw:rotation` to 0, 45, 90 or 135 degrees), then the distance between them by ratio. The table is the writer's own ([`hatch_form`]), read backwards. The definition and the fill that names
//! it are held as written (`odfdoc.rs`, `held.rs`), so nothing here is written back: this is what DiaCraft **draws**. A hatch of DiaCraft's own name is no stand-in: it is read as it was written.

use crate::read::values::units;
use crate::write::styling::fx::hatch_form;

/// Where [`hatch_form`] is asked: every number a fill pattern of a hatch can have.
const MOST_PATTERN: u8 = 24;

/// The cells the reader gives a fill of the hatch: the pattern and the colour of its lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StandIn {
    pub pattern: u8,
    pub colour: [u8; 3],
}

/// The pattern that stands in for a hatch of the kind `style`, the direction `rotation` and the distance `distance`, its lines of the colour `colour`. An absent `style` is `single`; a `rotation` with no
/// unit is in tenths of a degree, as LibreOffice writes it, and one that is no number is 0; a distance that is no length above 0 takes the widest pattern. An absent colour is black.
pub(crate) fn stand_in(style: Option<&str>, rotation: Option<&str>, distance: Option<&str>, colour: Option<&str>) -> StandIn {
    let crossed = matches!(style, Some("double" | "triple"));
    let degrees = rotation.and_then(degrees_of).unwrap_or(0.0);
    let inches = distance.and_then(units::length).map(|l| l.inches).filter(|d| d.is_finite() && *d > 0.0);
    StandIn { pattern: nearest(crossed, degrees, inches), colour: colour.and_then(units::rgb).unwrap_or([0; 3]) }
}

/// The degrees a `draw:rotation` says.
fn degrees_of(text: &str) -> Option<f64> {
    let has_unit = text.ends_with("deg") || text.ends_with("rad") || text.ends_with("grad");
    let degrees = units::angle_degrees(text)?;
    let degrees = if has_unit { degrees } else { degrees / 10.0 };
    degrees.is_finite().then_some(degrees)
}

/// The pattern of DiaCraft's table nearest to lines of the direction `degrees` and the distance `inches`. A cross looks the same a quarter turn on, single lines half a turn on.
fn nearest(crossed: bool, degrees: f64, inches: Option<f64>) -> u8 {
    let period = if crossed { 90.0 } else { 180.0 };
    let target = degrees.rem_euclid(period);
    let kind = if crossed { "double" } else { "single" };
    // The turn and the spacing of each pattern of the kind.
    let forms = (1..=MOST_PATTERN).filter_map(|pattern| {
        let (style, rotation, distance) = hatch_form(pattern)?;
        let turn = (f64::from(rotation).rem_euclid(period) - target).abs();
        let spacing = units::length(distance)?.inches;
        (style == kind).then_some((pattern, turn.min(period - turn), spacing))
    });
    let least = forms.clone().map(|(_, turn, _)| turn).fold(f64::INFINITY, f64::min);
    // How far the spacing is by ratio; where no distance is said, the widest is the nearest. Of two the same, the higher number, whose lines are thin.
    let off = |spacing: f64| inches.map_or(-spacing, |d| (d / spacing).ln().abs());
    forms
        .filter(|(_, turn, _)| *turn <= least + 1e-9)
        .min_by(|a, b| off(a.2).total_cmp(&off(b.2)).then_with(|| b.0.cmp(&a.0)))
        .map_or(1, |(pattern, _, _)| pattern)
}
