//! Which ticks and numbers a ruler draws at a zoom: **the one rule for the window's ruler and for a press of an arrow
//! key**, which takes the ticks drawn.
//!
//! A tick is drawn only where its ticks stand a whole number of the screen's pixels apart, give or take a fortieth, and not closer than the density's least distance. A
//! number stands at whole units from 30 pixels on, and at a part of a unit only where one is at least 192 points long; every step of the ticks divides the distance of two
//! numbers.

use diacraft_units::Unit;

use super::SLACK;

/// The least distance between two drawn ticks, in pixels of the screen, at the ruler's density: 32 (Fine) gives 3, 16 (Normal) gives 6, 8 (Coarse) gives 12.
const TICK_LEAST: [(i64, f64); 3] = [(32, 3.0), (16, 6.0), (8, 12.0)];

/// The largest multiple of the least distance, at a display scaling of 3 and up; 2 from a scaling of 2.
const MOST_SCALES: f64 = 3.0;

/// How far from a whole number of pixels the distance of two ticks may be, as a part of that distance.
const WHOLE_WITHIN: f64 = 1.0 / 40.0;

/// Numbers at whole units (feet, on a ruler in feet and inches) stand at least this many pixels of the screen apart.
const WHOLE_NUMBERS_APART: f64 = 30.0;

/// A part of a unit is numbered only where a part is at least this many points long, and then the finest part of the unit's ladder that is.
const PART_NUMBERS_APART: f64 = 192.0;

/// The room a ruler's number takes along the ruler, in points: each of its characters, and the space kept after it. Digits of the ruler's type are under [`CHARACTER_ROOM`] wide.
const CHARACTER_ROOM: f64 = 6.0;
const NUMBER_ROOM: f64 = 4.0;
const FEWEST_DIGITS: usize = 3;

/// The least binary part a ruler's tick may be, as a power of two of its unit, and the most steps a search takes: a bound for a hostile zoom.
const LEAST_HALVING: i32 = -20;
const MOST_STEPS: usize = 60;

/// What a ruler draws at one zoom, in the ruler's unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulerSteps {
    /// The distance between the ticks, and so the step of a press of an arrow key: the ticks of a ruler are its whole multiples, counted from its zero.
    pub tick: f64,
    /// The distance between two numbers, for numbers of up to three digits.
    pub number: f64,
}

/// The ticks and numbers of a ruler in `unit` at `density` (`XRulerDensity`, `YRulerDensity`), at `points_per_unit` points of the window to a unit, on a display of
/// `scaling` pixels to a point. `None` for numbers that make no ruler.
pub fn ruler_steps(unit: Unit, density: f64, points_per_unit: f64, scaling: f64) -> Option<RulerSteps> {
    if !(points_per_unit.is_finite() && points_per_unit > 0.0) {
        return None;
    }
    let scaling = if scaling.is_finite() && scaling > 0.0 { scaling } else { 1.0 };
    let pixels = points_per_unit * scaling;
    let number = number_step(unit, points_per_unit, pixels);
    let least = ruler_least_pixels(density, scaling) / pixels;
    let tick = finest_tick(unit, least, pixels, number);
    let steps = RulerSteps { tick, number };
    [tick, number].iter().all(|step| step.is_finite() && *step > 0.0).then_some(steps)
}

/// The least distance in pixels of the screen between two ticks at the ruler's density: three times as large on a display of 3 pixels to a point and more, twice from 2.
/// Any density but the three reads as Normal.
#[expect(clippy::cast_possible_truncation, reason = "a ruler density is a whole number cell")]
fn ruler_least_pixels(density: f64, scaling: f64) -> f64 {
    let wanted = density.round() as i64;
    let least = TICK_LEAST.iter().find(|(d, _)| *d == wanted).unwrap_or(&TICK_LEAST[1]).1;
    least * scaling.floor().clamp(1.0, MOST_SCALES)
}

/// Whether a tick `pixels` pixels of the screen from the next is drawn sharp enough: within a fortieth of that distance of a whole number.
fn is_whole_pixels(pixels: f64) -> bool {
    (pixels - pixels.round()).abs() <= pixels * WHOLE_WITHIN * (1.0 + SLACK)
}

/// The finest tick at least `least` apart that divides the numbers' distance and falls on whole pixels. A ruler in 1, 2 and 5 has the middle between two numbers when
/// no finer step does; one counted in halves, or in feet and inches, then draws the finest step the density has room for, and the middle where that step does not divide
/// the distance (2 in does not divide 5).
fn finest_tick(unit: Unit, least: f64, pixels: f64, number: f64) -> f64 {
    let halves = counts_in_halves(unit);
    let first = first_step(unit, least);
    let end = if halves { number } else { number / 2.0 };
    let mut step = first;
    for _ in 0..MOST_STEPS {
        if step >= end * (1.0 - SLACK) {
            break;
        }
        if is_multiple(number, step) && is_whole_pixels(step * pixels) {
            return step;
        }
        step = next_ruler_step(unit, step);
    }
    if !halves {
        end
    } else if first >= number {
        number
    } else if is_multiple(number, first) {
        first
    } else {
        number / 2.0
    }
}

/// The unit that parts are parts of: a foot, which is 12 of its inches, on a ruler in feet and inches, else one of the ruler's units.
fn whole_unit(unit: Unit) -> f64 {
    if unit == Unit::FeetInches { 12.0 } else { 1.0 }
}

/// The distance between two numbers: where a part of a unit (of a foot, in feet and inches) is at least 192 points long, the finest such part of the
/// unit's ladder, else the first of 1, 2, 5, 10 and so on whole units (feet) that is 30 pixels long. A number of three digits never touches the next.
fn number_step(unit: Unit, points_per_unit: f64, pixels: f64) -> f64 {
    let whole = whole_unit(unit);
    let is_part = |step: f64| step < whole * (1.0 - SLACK);
    let part = first_step(unit, PART_NUMBERS_APART / points_per_unit);
    let mut step = if is_part(part) { part } else { whole * ladder_at_least(WHOLE_NUMBERS_APART / (pixels * whole)).max(1.0) };
    for _ in 0..MOST_STEPS {
        if step * points_per_unit >= ruler_number_room(step, FEWEST_DIGITS, false) {
            break;
        }
        step = if is_part(step) { next_ruler_step(unit, step) } else { whole * ladder_at_least(step / whole * 1.5) };
    }
    step
}

/// The next coarser step of the ladder a ruler in `unit` ticks by: twice the step in halves, the next of the feet and inches ladder, else the next of 1, 2 and 5.
pub fn next_ruler_step(unit: Unit, step: f64) -> f64 {
    match unit {
        Unit::FeetInches => feet_ladder_at_least(step * 1.5),
        _ if counts_in_halves(unit) => step * 2.0,
        _ => ladder_at_least(step * 1.5),
    }
}

/// The first step of the ladder of `unit` that is at least `least`.
fn first_step(unit: Unit, least: f64) -> f64 {
    match unit {
        Unit::FeetInches => feet_ladder_at_least(least),
        _ if counts_in_halves(unit) => binary_at_least(least),
        _ => ladder_at_least(least),
    }
}

/// The next step after `step` for the numbers a window writes, where those of `step` would touch: the next of its ladder that is a whole number of `step`s, so that the
/// ticks under the numbers stay.
pub fn next_number_step(unit: Unit, step: f64) -> f64 {
    let mut next = next_ruler_step(unit, step);
    for _ in 0..MOST_STEPS {
        if is_multiple(next, step) {
            break;
        }
        next = next_ruler_step(unit, next);
    }
    next
}

/// The points a number of a ruler whose numbers are `step` apart takes, for one of `digits` whole digits (three at least) and a sign when `negative`.
pub fn ruler_number_room(step: f64, digits: usize, negative: bool) -> f64 {
    // A number is a whole multiple of the step, so it has no more decimals than the step has.
    let decimals = (0..=12).find(|d| is_multiple(step * 10f64.powi(*d), 1.0)).unwrap_or(12);
    let part = usize::try_from(decimals).map_or(0, |d| if d == 0 { 0 } else { d + 1 });
    let characters = u32::try_from(digits.max(FEWEST_DIGITS) + part + usize::from(negative)).unwrap_or(u32::MAX);
    f64::from(characters) * CHARACTER_ROOM + NUMBER_ROOM
}

/// Whether `whole` is a whole number of at least one `part`, but for the arithmetic.
fn is_multiple(whole: f64, part: f64) -> bool {
    let times = whole / part;
    times >= 1.0 - SLACK && (times - times.round()).abs() <= SLACK * times
}

/// The smallest binary part, or doubling, of a unit that is at least `least` (a hair under it is enough, as a view's scale is not to the last bit).
fn binary_at_least(least: f64) -> f64 {
    let mut pitch = 2f64.powi(LEAST_HALVING);
    for _ in 0..MOST_STEPS {
        if pitch >= least * (1.0 - SLACK) {
            break;
        }
        pitch *= 2.0;
    }
    pitch
}

/// The first step of a ruler in feet and inches that is at least `least` inches: binary parts of an inch up to 1 in, then 3 and 6 in, then whole feet by 1, 2 and 5 times
/// a power of ten.
fn feet_ladder_at_least(least: f64) -> f64 {
    let enough = least * (1.0 - SLACK);
    if enough <= 1.0 {
        return binary_at_least(least);
    }
    match [3.0, 6.0].into_iter().find(|step| *step >= enough) {
        Some(step) => step,
        None => 12.0 * ladder_at_least(least / 12.0).max(1.0),
    }
}

/// The smallest of 1, 2 and 5 times a power of ten that is at least `x`; 1 for an `x` that is not above 0.
fn ladder_at_least(x: f64) -> f64 {
    if !(x.is_finite() && x > 0.0) {
        return 1.0;
    }
    let base = 10f64.powf(x.log10().floor().clamp(-9.0, 15.0));
    [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * base).find(|c| *c >= x * (1.0 - SLACK)).unwrap_or(10.0 * base)
}

/// Whether a ruler counts in halves (eighths and their doublings), against tens: the fractional inch and mile (`IN_F`,
/// `MI_F`), and feet and inches, whose ruler writes inches; every other unit, the decimal inch and mile among them, steps by 1, 2 and 5 times a power of ten, as the reference's
/// ruler on a decimal-inch page read.
pub fn counts_in_halves(unit: Unit) -> bool {
    matches!(unit, Unit::InchFine | Unit::MileFine | Unit::FeetInches)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/grid/steps/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/grid/steps/kani_proofs.rs"]
mod kani_proofs;
