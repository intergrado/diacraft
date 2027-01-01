//! The numbers and ticks of a ruler: the decimals of a number (`label_decimals`), the length of a tick (`tick_share`, `between_length`).
//!
//! **What is not proved here:** that the longest tick between two numbers ends a point short of the glyphs is a product of a quotient, which has no answer in 300 seconds; the unit test
//! `the_longest_tick_between_two_numbers_ends_a_point_short_of_the_glyphs` goes over every 1,024th of a point. `runs_under` and `written_step` walk the engine's ladder of steps, `log10` and `powf` in it, which Kani does not model, and `runs_under` makes a list as it
//! goes. That both walks end, on steps above 0 that divide the numbers' distance, is held by `the_runs_of_ticks_divide_the_distance_of_the_numbers_at_every_zoom` of the unit tests.
use super::*;

/// Any number that `log10` could give for a number above 0: none is NaN or an infinity.
fn any_logarithm(_of: f64) -> f64 {
    let found: f64 = kani::any();
    kani::assume(found.is_finite());
    found
}

/// 10 to the power of 3 to 12, the only powers `label_decimals` asks for.
fn power_of_ten(base: f64, power: i32) -> f64 {
    const POWERS: [f64; 10] = [1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12];
    assert!((base == 10.0) & (3 <= power) & (power <= 12));
    POWERS[usize::try_from(power - 3).unwrap_or(0)]
}

/// `label_decimals` for **any** distance of two numbers up to 1E290 (a thousandfold of the largest numbers there are is none), NaN, both infinities, 0 and one under 0 included, whatever its
/// logarithm: 3 to 12 decimals, and 3 for a distance that is none.
#[kani::proof]
#[kani::unwind(12)]
#[kani::stub(f64::log10, any_logarithm)]
#[kani::stub(f64::powi, power_of_ten)]
fn a_number_of_a_ruler_takes_three_to_twelve_decimals() {
    let step: f64 = kani::any();
    kani::assume(!(step > 1.0e290) | step.is_infinite());
    let decimals = label_decimals(step);
    assert!((3 <= decimals) & (decimals <= 12));
    assert!((step.is_finite() & (step > 0.0)) | (decimals == 3));
    kani::cover!(step.is_nan(), "no distance");
    kani::cover!(decimals == 12, "the most");
    kani::cover!((decimals == 3) & (step == 0.125), "an eighth");
}

/// `tick_share` for a tick **any** whole number of ticks from zero, with up to four runs of ticks, each one that no tick falls on or 1 to 256 ticks apart: nothing is divided by 0 and the tick is shorter than
/// a number's. `runs_under` hands over 1 tick or more for each run that a tick falls on, which is what keeps the remainders from a panic.
#[kani::proof]
#[kani::unwind(6)]
fn a_tick_between_two_numbers_is_shorter_than_one_at_a_number() {
    let run = || kani::any::<bool>().then(|| i64::from(kani::any::<u8>()) + 1);
    let runs = [run(), run(), run(), run()];
    let held = usize::from(kani::any::<u8>() % 5);
    let k = i64::from(kani::any::<i16>());
    let share = tick_share(k, &runs[..held]);
    assert!((share >= FINEST_SHARE) & (share <= RANK_SHARES[0]));
    kani::cover!(share == FINEST_SHARE, "a tick of no run");
    kani::cover!(share == RANK_SHARES[3], "a tick of the fourth run");
    kani::cover!((share == RANK_SHARES[0]) & (k != 0), "a tick of the coarsest run");
}

/// `between_length` for glyphs of **any** depth, both infinities included: from nothing to the ruler's thickness, and nothing where the glyphs reach the ruler's foot.
#[kani::proof]
fn the_ticks_between_two_numbers_stay_in_the_ruler() {
    let depth: f32 = kani::any();
    kani::assume(!depth.is_nan());
    let length = between_length(depth);
    assert!((0.0 <= length) & (length <= RULER_THICKNESS));
    assert!((depth < RULER_THICKNESS - CLEAR_OF_NUMBERS) | (length == 0.0));
    kani::cover!((length == 0.0) & depth.is_finite(), "glyphs as high as the ruler");
    kani::cover!((length > 10.0) & (depth > 9.0), "the glyphs of the ruler's font");
}
