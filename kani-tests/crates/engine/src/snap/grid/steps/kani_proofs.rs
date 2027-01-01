//! Kani harnesses of the steps a ruler ticks and numbers by. A press of an arrow key moves a shape by them, so each must be a finite number above 0.
//!
//! `log10` and `powf` have no exact model in Kani. [`ladder_at_least`] is proved with a logarithm that may be wrong ([`any_logarithm`]) and with one right to a part in 10^12
//! ([`a_logarithm`]), and with the exact powers of ten. Each search goes at most [`MOST_STEPS`] times round and is proved with stand-ins that may give any answer the functions it calls
//! can give, so what holds of it holds with those. **The step that a search goes on by is larger than the last:** it is one of the 76 steps of the ladder in 1, 2 and 5, the 61 powers of
//! two or the steps in feet, and a unit test goes over every one. In halves it is proved here for any number.
//!
//! **A search of any length** is proved in three rounds ([`any_later_step_and_then_the_last`]). What a round does depends on its step alone, so the second round, with any larger step, stands for
//! every later one, and the third ends the search as the count of rounds would.

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// [`finest_tick`] on a ruler in `$one` or `$other`, for a distance of two numbers of **every** size from 2^-1000 to 2^997 (a power of two), whatever the ladder, the division and the pixels
/// say: a tick above 0 that is no more than `$most`. (With any number for the distance the product with a hair under 1 had no answer in 300 seconds. A unit test goes over other distances.)
macro_rules! the_finest_tick_is_above_zero {
    ($harness:ident, $one:expr, $other:expr, |$number:ident| $most:expr) => {
        #[kani::proof]
        #[kani::unwind(5)]
        #[kani::stub(first_step, any_first_step_of)]
        #[kani::stub(next_ruler_step, any_later_step_and_then_the_last)]
        #[kani::stub(is_multiple, any_answer)]
        #[kani::stub(is_whole_pixels, any_sharpness)]
        fn $harness() {
            let $number = any_power_of_two();
            let unit = if kani::any() { $one } else { $other };
            let tick = finest_tick(unit, kani::any(), 1.0, $number);
            let most = $most;
            assert!(tick > 0.0 && tick <= most);
            kani::cover!(tick == most, "the largest tick there is");
            kani::cover!(tick < most, "a finer one");
        }
    };
}

/// Ten to the powers -9 to 15, which the ladder goes by.
const TENS: [f64; 25] = [
    1.0e-9, 1.0e-8, 1.0e-7, 1.0e-6, 1.0e-5, 1.0e-4, 1.0e-3, 1.0e-2, 1.0e-1, 1.0, 1.0e1, 1.0e2, 1.0e3, 1.0e4, 1.0e5, 1.0e6, 1.0e7, 1.0e8, 1.0e9,
    1.0e10, 1.0e11, 1.0e12, 1.0e13, 1.0e14, 1.0e15,
];

/// The first and the last step of the ladder in 1, 2 and 5, and the most a step in feet and inches is.
const FIRST_RUNG: f64 = 1.0e-9;
const LAST_RUNG: f64 = 1.0e16;
const LAST_FOOT: f64 = 1.2e17;

/// The least and the most a power of two of [`binary_at_least`] is.
const LEAST_PART: f64 = 1.0 / 1_048_576.0;
const MOST_PART: f64 = 1_099_511_627_776.0;

/// How many steps [`any_later_step_and_then_the_last`] has given.
static GIVEN: AtomicU64 = AtomicU64::new(0);

/// How many rooms [`any_room_and_then_none`] has given.
static ROOMS: AtomicU64 = AtomicU64::new(0);

/// `f64::powf` of 10 to a whole power from -9 to 15, exactly.
fn power_of_ten(base: f64, power: f64) -> f64 {
    assert!(base == 10.0 && power >= -9.0 && power <= 15.0 && power == power.floor());
    TENS[(power as i32 + 9) as usize]
}

/// `f64::powi` of 2 to the power [`LEAST_HALVING`], exactly.
fn least_part(base: f64, power: i32) -> f64 {
    assert!(base == 2.0 && power == LEAST_HALVING);
    LEAST_PART
}

/// `f64::log10` as a library that may be wrong: any finite number.
fn any_logarithm(_x: f64) -> f64 {
    let log: f64 = kani::any();
    kani::assume(log.is_finite());
    log
}

/// `f64::log10` of a number from 10^-9 to 10^16, right to a part in 10^12: beside a power of ten its whole part may be that of either side.
fn a_logarithm(x: f64) -> f64 {
    let at: usize = kani::any();
    kani::assume(at < TENS.len());
    let above = if at + 1 < TENS.len() { TENS[at + 1] } else { LAST_RUNG };
    kani::assume(x >= TENS[at] * (1.0 - 1.0e-12) && x <= above * (1.0 + 1.0e-12));
    at as f64 - 9.0
}

fn from_to(least: f64, most: f64) -> f64 {
    let number: f64 = kani::any();
    kani::assume(number >= least && number <= most);
    number
}

/// [`ladder_at_least`] as [`feet_ladder_at_least`] takes it: any number the ladder can give.
fn any_rung(_x: f64) -> f64 {
    from_to(FIRST_RUNG, LAST_RUNG)
}

/// [`first_step`], in the same way.
fn any_first_step_of(_unit: Unit, _least: f64) -> f64 {
    from_to(FIRST_RUNG, LAST_FOOT)
}

/// [`next_ruler_step`] as a search takes it: any number larger than `step`, up to 10^300, and then the largest number there is, which ends the search.
fn any_later_step_and_then_the_last(_unit: Unit, step: f64) -> f64 {
    if GIVEN.fetch_add(1, Ordering::Relaxed) > 0 {
        return f64::MAX;
    }
    let next: f64 = kani::any();
    kani::assume(next > step && next <= 1.0e300);
    next
}

/// [`ruler_number_room`] as a search takes it: any room twice, and then none, which ends the search.
fn any_room_and_then_none(_step: f64, _digits: usize, _negative: bool) -> f64 {
    if ROOMS.fetch_add(1, Ordering::Relaxed) > 1 { 0.0 } else { from_to(22.0, 1.0e12) }
}

/// [`next_ruler_step`]: any larger step, up to the largest a ladder has.
fn any_larger_step(_unit: Unit, step: f64) -> f64 {
    let next = from_to(FIRST_RUNG, LAST_FOOT);
    kani::assume(next > step);
    next
}

/// [`number_step`] and [`finest_tick`] with an answer of any kind, none of which [`ruler_steps`] may let through as a step that is none.
fn any_number_step(_unit: Unit, _points_per_unit: f64, _pixels: f64) -> f64 {
    kani::any()
}

fn any_tick(_unit: Unit, _least: f64, _pixels: f64, _number: f64) -> f64 {
    kani::any()
}

/// The same two with the answers that are proved of them.
fn a_number_step(_unit: Unit, _points_per_unit: f64, _pixels: f64) -> f64 {
    from_to(FIRST_RUNG, LAST_FOOT)
}

fn a_tick(_unit: Unit, _least: f64, _pixels: f64, number: f64) -> f64 {
    let tick: f64 = kani::any();
    kani::assume(tick > 0.0 && tick <= number);
    tick
}

fn any_answer(_whole: f64, _part: f64) -> bool {
    kani::any()
}

/// [`is_multiple`] in a search that it ends: any answer, and yes for the number that ends the search.
fn any_answer_and_yes_for_the_last(whole: f64, _part: f64) -> bool {
    whole == f64::MAX || kani::any()
}

fn any_sharpness(_pixels: f64) -> bool {
    kani::any()
}

/// A number of any size from 2^-1000 to 2^997, a power of two.
fn any_power_of_two() -> f64 {
    let power: u64 = kani::any();
    kani::assume(power >= 23 && power <= 2_020);
    f64::from_bits(power << 52)
}

/// A unit of each kind a ruler counts in: halves, feet and inches, millimetres and decimal inches.
fn any_unit() -> Unit {
    let kinds = [Unit::InchFine, Unit::FeetInches, Unit::Millimetre, Unit::Inch];
    let at: usize = kani::any();
    kani::assume(at < kinds.len());
    kinds[at]
}

/// [`ladder_at_least`], for **every** number and whatever the library says its logarithm is: a step from 10^-9 to 10^16, and 1 for what is not a finite number above 0.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(f64::log10, any_logarithm)]
#[kani::stub(f64::powf, power_of_ten)]
fn a_step_of_the_ladder_is_from_a_billionth_to_ten_to_the_sixteenth_for_every_number() {
    let x: f64 = kani::any();
    let step = ladder_at_least(x);
    assert!(step >= FIRST_RUNG && step <= LAST_RUNG);
    if !(x.is_finite() && x > 0.0) {
        assert!(step == 1.0);
    }
    kani::cover!(step == LAST_RUNG, "the last step");
    kani::cover!((step == FIRST_RUNG) & (x > 0.0), "the first step");
    kani::cover!(x.is_nan(), "no number");
}

/// [`ladder_at_least`], for **every** number from 10^-9 to 10^16 and a logarithm right to a part in 10^12: the step reaches the number, but for two parts in 10^9.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(f64::log10, a_logarithm)]
#[kani::stub(f64::powf, power_of_ten)]
fn a_step_of_the_ladder_reaches_the_number() {
    let x = from_to(FIRST_RUNG, LAST_RUNG);
    let step = ladder_at_least(x);
    assert!(step * 1.000_000_002 >= x);
    kani::cover!((x > 2.0) & (step == 2.0), "a number a hair over a step");
    kani::cover!((x == 1.0e3) & (step == 1.0e3), "a power of ten");
}

/// [`ladder_at_least`], for the same numbers: every step of the ladder that is smaller than the one given is under the number.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(f64::log10, a_logarithm)]
#[kani::stub(f64::powf, power_of_ten)]
fn no_smaller_step_of_the_ladder_reaches_the_number() {
    let x = from_to(FIRST_RUNG, LAST_RUNG);
    let step = ladder_at_least(x);
    let at: usize = kani::any();
    kani::assume(at < TENS.len());
    let one = TENS[at];
    assert!(one >= step || one < x);
    assert!(2.0 * one >= step || 2.0 * one < x);
    assert!(5.0 * one >= step || 5.0 * one < x);
    kani::cover!((x > 1.999) & (x < 2.0) & (step == 2.0), "a number just under a step");
}

/// [`binary_at_least`], for **every** number: a power of two from 2^-20 to 2^40, which reaches the number, but for two parts in 10^9, where one can, and half of which does not.
#[kani::proof]
#[kani::unwind(62)]
#[kani::stub(f64::powi, least_part)]
fn a_binary_part_is_the_smallest_power_of_two_that_reaches_the_number() {
    let least: f64 = kani::any();
    let part = binary_at_least(least);
    assert!(part >= LEAST_PART && part <= MOST_PART);
    assert!(part.to_bits() << 12 == 0, "a power of two");
    if least <= MOST_PART {
        assert!(part * 1.000_000_002 >= least);
        assert!(part == LEAST_PART || part * 0.5 < least);
    } else {
        assert!(part == MOST_PART);
    }
    kani::cover!((part == 0.25) & (least < 0.25), "a number between two parts");
    kani::cover!(least.is_nan() & (part == MOST_PART), "no number takes the most");
    kani::cover!(least < 0.0, "a number below 0 takes the least");
}

/// [`feet_ladder_at_least`], for **every** number: a finite step above 0. Up to 1 in it is a binary part of at most an inch, then 3 in, 6 in and a foot or more.
#[kani::proof]
#[kani::unwind(62)]
#[kani::stub(f64::powi, least_part)]
#[kani::stub(ladder_at_least, any_rung)]
fn a_step_in_feet_and_inches_is_a_part_of_an_inch_then_3_and_6_inches_and_a_foot_or_more() {
    let least: f64 = kani::any();
    let step = feet_ladder_at_least(least);
    assert!(step >= LEAST_PART && step <= LAST_FOOT);
    if least <= 1.0 {
        assert!(step <= 1.0);
    } else if least > 1.000_000_002 && least <= 3.0 {
        assert!(step == 3.0);
    } else if least > 3.000_000_006 && least <= 6.0 {
        assert!(step == 6.0);
    } else if !(least <= 6.000_000_012) {
        assert!(step >= 12.0);
    }
    kani::cover!(step == 0.5, "half an inch");
    kani::cover!(step == 3.0, "3 in");
    kani::cover!(step == 6.0, "6 in");
    kani::cover!((step == 12.0) & least.is_nan(), "no number");
    kani::cover!(step > 12.0, "more than a foot");
}

/// [`next_ruler_step`] on a ruler counted in halves, for **every** step above 0 up to 10^300: twice the step, finite and larger.
#[kani::proof]
fn the_next_step_in_halves_is_twice_the_last() {
    let step: f64 = kani::any();
    kani::assume(step > 0.0 && step <= 1.0e300);
    for unit in [Unit::InchFine, Unit::MileFine] {
        let next = next_ruler_step(unit, step);
        assert!(next.is_finite() && next > step && next - step == step);
    }
    kani::cover!(step == 0.125, "an eighth");
}

/// [`ruler_least_pixels`], for **every** density and scaling above 0: 3 pixels at Fine, 12 at Coarse and 6 at any other density, once, twice or three times as large by the whole part of the
/// scaling.
#[kani::proof]
#[kani::unwind(5)]
fn the_least_distance_of_two_ticks_is_that_of_the_density_once_to_three_times() {
    let (density, scaling): (f64, f64) = (kani::any(), kani::any());
    kani::assume(scaling.is_finite() && scaling > 0.0);
    let pixels = ruler_least_pixels(density, scaling);
    let once = if density > 31.5 && density < 32.5 {
        3.0
    } else if density > 7.5 && density < 8.5 {
        12.0
    } else {
        assert!(pixels == 6.0 || pixels == 12.0 || pixels == 18.0 || density == 31.5 || density == 7.5);
        return;
    };
    let times = if scaling < 2.0 {
        1.0
    } else if scaling < 3.0 {
        2.0
    } else {
        3.0
    };
    assert!(pixels == once * times);
    kani::cover!((density == 32.0) & (scaling == 1.25) & (pixels == 3.0), "Fine at 125 %");
    kani::cover!((density == 8.0) & (scaling > 100.0) & (pixels == 36.0), "Coarse on a display of any scaling");
}

/// [`is_multiple`] of eighths, for **every** count up to 65,535: a whole number of them is one, and a half more is none. Nothing is a multiple of what is larger than it.
#[kani::proof]
fn a_whole_number_of_eighths_is_a_multiple_and_a_half_more_is_none() {
    let count: u16 = kani::any();
    let whole = f64::from(count) * 0.125;
    assert!(is_multiple(whole, 0.125) == (count >= 1));
    assert!(!is_multiple(whole + 0.0625, 0.125));
    assert!(!is_multiple(0.0625, 0.125));
}

/// [`is_whole_pixels`], for **every** distance from 20 pixels on: a tick is sharp there wherever it falls, since half a pixel is a fortieth of 20. Under 10 pixels a distance of a whole
/// number is sharp and a quarter more is not.
#[kani::proof]
fn every_distance_from_20_pixels_on_is_sharp_and_under_10_only_a_whole_one() {
    let pixels = from_to(20.0, 1.0e300);
    assert!(is_whole_pixels(pixels));
    let few: u8 = kani::any();
    kani::assume(few >= 1 && few <= 9);
    assert!(is_whole_pixels(f64::from(few)));
    assert!(!is_whole_pixels(f64::from(few) + 0.25));
    kani::cover!(pixels == 20.5, "half a pixel over 20");
}

the_finest_tick_is_above_zero!(
    the_finest_tick_in_halves_is_above_zero_and_no_more_than_the_distance_of_two_numbers,
    Unit::InchFine,
    Unit::FeetInches,
    |number| number
);
the_finest_tick_is_above_zero!(
    the_finest_tick_in_1_2_and_5_is_above_zero_and_no_more_than_half_the_distance_of_two_numbers,
    Unit::Millimetre,
    Unit::Inch,
    |number| number / 2.0
);

/// [`next_number_step`], for **every** step up to 10^200 and whatever the division says: finite and larger than the step.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(next_ruler_step, any_later_step_and_then_the_last)]
#[kani::stub(is_multiple, any_answer_and_yes_for_the_last)]
fn the_next_distance_of_two_numbers_is_larger_than_the_last() {
    let step = from_to(FIRST_RUNG, 1.0e200);
    let next = next_number_step(any_unit(), step);
    assert!(next.is_finite() && next > step);
}

/// [`ruler_number_room`], for **every** number of digits that leaves room to count and whatever the division says of the decimals: room for three characters at least, and for each digit.
#[kani::proof]
#[kani::unwind(15)]
#[kani::stub(f64::powi, any_power)]
#[kani::stub(is_multiple, any_answer)]
fn a_number_has_room_for_each_of_its_digits_and_three_at_least() {
    let digits: usize = kani::any();
    kani::assume(digits <= usize::MAX - 14);
    let negative: bool = kani::any();
    let room = ruler_number_room(1.0, digits, negative);
    assert!(room >= 22.0 && room <= 6.0 * f64::from(u32::MAX) + 4.0);
    if let Ok(digits) = u16::try_from(digits) {
        assert!(room >= f64::from(digits) * 6.0 + 4.0);
        assert!(room <= f64::from(digits.max(3)) * 6.0 + 88.0);
    }
    kani::cover!(room == 22.0, "three digits");
    kani::cover!(negative & (room == 28.0), "a sign and three digits");
}

/// `f64::powi`: any finite number.
fn any_power(_base: f64, _power: i32) -> f64 {
    from_to(-1.0e300, 1.0e300)
}

/// [`number_step`], for points to a unit of **every** size (a power of two), whatever the ladders say and the numbers need: a finite step above 0, no larger than the last of the ladder in feet.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(first_step, any_first_step_of)]
#[kani::stub(ladder_at_least, any_rung)]
#[kani::stub(next_ruler_step, any_larger_step)]
#[kani::stub(ruler_number_room, any_room_and_then_none)]
fn the_distance_of_two_numbers_is_finite_and_above_zero() {
    let points_per_unit = any_power_of_two();
    let step = number_step(any_unit(), points_per_unit, points_per_unit);
    assert!(step >= FIRST_RUNG && step <= LAST_FOOT);
    kani::cover!(points_per_unit < 1.0e-200, "a unit far under a point");
    kani::cover!(points_per_unit > 1.0e200, "a unit far over a window");
}

/// [`ruler_steps`], for **every** density and points to a unit, and whatever [`number_step`] and [`finest_tick`] answer: none, or two steps that are finite and above 0. None for points to a unit
/// that are not a finite number above 0.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(number_step, any_number_step)]
#[kani::stub(finest_tick, any_tick)]
fn a_ruler_has_two_steps_that_are_finite_and_above_zero_or_none() {
    let points_per_unit: f64 = kani::any();
    let got = ruler_steps(any_unit(), kani::any(), points_per_unit, 1.0);
    if !(points_per_unit.is_finite() && points_per_unit > 0.0) {
        assert!(got.is_none());
    }
    if let Some(steps) = got {
        assert!(steps.tick.is_finite() && steps.tick > 0.0);
        assert!(steps.number.is_finite() && steps.number > 0.0);
    }
    kani::cover!(got.is_some(), "a ruler");
    kani::cover!(got.is_none() & (points_per_unit == 96.0), "an answer that is no step");
}

/// [`ruler_steps`] with the answers that are proved of [`number_step`] and [`finest_tick`], for **every** scaling up to a million, one that is no number too, and points to a unit of every size
/// (a power of two) whose pixels are a finite number: there are steps. (Kani reports a finite number over an infinity as no number, which it is not: a unit test goes over the zooms whose pixels
/// are infinite.)
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(number_step, a_number_step)]
#[kani::stub(finest_tick, a_tick)]
fn a_ruler_at_any_zoom_has_steps() {
    let scaling: f64 = kani::any();
    kani::assume(!(scaling > 1.0e6 && scaling.is_finite()));
    let got = ruler_steps(any_unit(), 32.0, any_power_of_two(), scaling);
    assert!(got.is_some_and(|steps| steps.tick <= steps.number));
    kani::cover!(scaling.is_nan(), "a scaling that is no number");
    kani::cover!((scaling > 0.0) & (scaling < 1.0e-300), "a scaling of almost nothing");
}
