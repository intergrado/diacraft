//! Kani proofs of the clamps of a sketch's cells ([`Cells::clamped`]), for **every** `f64` in each cell: the amount is its whole part from 0 to 25
//! (25 past that range), a change from 0 to 1 is kept and any other counts as 0.1414, the line weight is held from 0 to 50 points, and the seed is the
//! cell's whole part modulo 65,536, 0 above 2^31 - 1. A cell that is no finite number gives an amount of 5, and 0 for any other.
//!
//! Kani gives the float remainder any value at all, so the seed's harness stubs `f64::rem_euclid` by the exact remainder of whole numbers
//! ([`whole_remainder`]), which asserts what it is asked for.

use super::*;

/// 2^127, the first number an `i128` does not hold.
const TWO_TO_127: f64 = (1_u128 << 127) as f64;

/// `SketchAmount` for **every** `f64`: 5 for one that is not a finite number, else its whole part, and 25 for one above 25 or below 0.
#[kani::proof]
fn a_sketchs_amount_is_its_whole_part_from_0_to_25_and_25_past_that() {
    let v: f64 = kani::any();
    let got = Cells::clamped(v, 0.25, 0.5, 0.125, 7.0).amount;
    assert!(got <= 25);
    if !v.is_finite() {
        assert!(got == 5);
        kani::cover!(v.is_nan(), "an amount that is no number");
    } else if v <= -1.0 || v >= 26.0 {
        assert!(got == 25);
        kani::cover!(v < 0.0, "an amount below 0");
        kani::cover!(v > 1.0e300, "a huge amount");
    } else {
        // Whole numbers from 0 to 25 are exact in an f64.
        let k = f64::from(got);
        assert!((k <= v.max(0.0)) & (v < k + 1.0));
        kani::cover!((got == 12) & (v > 12.0), "a fraction is left out");
    }
}

/// A change that held `v`: itself from 0 to 1, 0.1414 past that range, and 0 for one that is not a finite number.
fn change_law(v: f64, got: f64) {
    if !v.is_finite() {
        assert!(got == 0.0);
    } else if (0.0..=1.0).contains(&v) {
        assert!(got == v);
    } else {
        assert!(got == 0.1414);
    }
    kani::cover!(v.is_nan(), "no number");
    kani::cover!(v == f64::INFINITY, "an infinity is 0");
    kani::cover!((v > 1.0) & v.is_finite(), "a number past 1");
    kani::cover!(v < 0.0, "a number below 0");
    kani::cover!((v > 0.0) & (v < 1.0), "a number kept");
}

/// `SketchLineChange` for **every** `f64` is kept from 0 to 1, counts as 0.1414 past that, and no other cell takes it.
#[kani::proof]
fn a_sketchs_line_change_is_kept_from_0_to_1() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, v, 0.5, 0.125, 7.0);
    change_law(v, got.line_change);
    assert!((got.amount == 3) & (got.fill_change == 0.5) & (got.line_weight == 0.125));
}

/// `SketchFillChange` for **every** `f64` is kept from 0 to 1, counts as 0.1414 past that, and no other cell takes it.
#[kani::proof]
fn a_sketchs_fill_change_is_kept_from_0_to_1() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, 0.25, v, 0.125, 7.0);
    change_law(v, got.fill_change);
    assert!((got.amount == 3) & (got.line_change == 0.25) & (got.line_weight == 0.125));
}

/// `SketchLineWeight` for **every** `f64` is held to 0 to 50 pt, in inches, and no other cell takes it.
#[kani::proof]
fn a_sketchs_line_weight_is_held_from_0_to_50_points() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, 0.25, 0.5, v, 7.0).line_weight;
    let most = 50.0 / 72.0;
    assert!((0.0..=most).contains(&got));
    if !v.is_finite() || v <= 0.0 {
        assert!(got == 0.0);
    } else if v >= most {
        assert!(got == most);
    } else {
        assert!(got == v);
    }
    kani::cover!(v == f64::INFINITY, "an infinity is 0, not the most");
    kani::cover!((v > most) & v.is_finite(), "a number past the most");
    kani::cover!((v > 0.0) & (v < most), "a number kept");
}

/// `f64::rem_euclid` of a whole number by 65,536, exactly: what is past 2^127 is a multiple of 65,536.
fn whole_remainder(x: f64, by: f64) -> f64 {
    assert!(by == 65_536.0);
    assert!(x.is_finite() && x == x.trunc());
    if x.abs() < TWO_TO_127 { f64::from((x as i128).rem_euclid(65_536) as u32) } else { 0.0 }
}

/// `SketchSeed` for **every** `f64`: 0 for one that is not a finite number or above 2^31 - 1, else its whole part modulo 65,536, a negative one's
/// non-negative remainder: the low 16 bits of the whole part as a two's complement number.
#[kani::proof]
#[kani::stub(f64::rem_euclid, whole_remainder)]
fn a_sketchs_seed_is_its_whole_part_modulo_65536_or_0() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, 0.25, 0.5, 0.125, v).seed;
    if !v.is_finite() || v >= 2_147_483_648.0 {
        assert!(got == 0);
        kani::cover!(v == 2_147_483_648.0, "one past the largest seed");
    } else if v.abs() < TWO_TO_127 {
        assert!(got == (v as i128) as u16);
        kani::cover!((v == -1.0) & (got == 65_535), "a seed below 0");
        kani::cover!((v > 65_536.5) & (got == 1), "a seed past 65,536 with a fraction");
    } else {
        assert!(got == 0);
        kani::cover!(v < 0.0, "a huge seed below 0");
    }
}
