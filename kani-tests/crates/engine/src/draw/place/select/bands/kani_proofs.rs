//! Kani harnesses of the band that a height is in ([`Bands::band_of`]). An edge is put in every band between those of its two ends, so a point of the edge finds it there when the band never falls
//! as the height grows. A unit test goes over points on the edges of loops of many sizes, and over loops with numbers that are none.

use std::mem::ManuallyDrop;

use super::*;

/// Bands that begin at `bottom`, `count` of them.
fn bands(bottom: f64, per_inch: f64, count: usize) -> ManuallyDrop<Bands> {
    ManuallyDrop::new(Bands { bottom, per_inch, bands: vec![Vec::new(); count] })
}

/// [`Bands::band_of`], for **every** bottom, number of bands to an inch and height within 10^300, and a height that is no number: one of the bands. (An infinite height beside no bands to an inch
/// makes no number, which Kani reports; the cast takes it for 0, and a unit test goes over such heights.)
#[kani::proof]
#[kani::unwind(5)]
fn every_height_is_in_one_of_the_bands() {
    let (bottom, per_inch, y): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(bottom.abs() <= 1.0e300 && per_inch >= 0.0 && per_inch <= 1.0e300 && !(y.abs() > 1.0e300));
    let count = if kani::any() { 1 } else { 3 };
    let band = bands(bottom, per_inch, count).band_of(y);
    assert!(band < count);
    assert!(!(y <= bottom || y.is_nan()) || band == 0);
    kani::cover!(band == 2, "the last band");
    kani::cover!(band == 1, "one between");
    kani::cover!(y.is_nan(), "a height that is no number");
}

/// [`Bands::band_of`], for **every** two heights and a bottom within 10^9 inches of 0, and bands of every size from 2^-30 to 2^30 inches (a power of two): the higher one is in no lower band.
#[kani::proof]
#[kani::unwind(5)]
fn a_higher_point_is_in_no_lower_band() {
    let (bottom, low, high): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(bottom.abs() <= 1.0e9 && low.abs() <= 1.0e9 && high.abs() <= 1.0e9 && low <= high);
    let power: u64 = kani::any();
    kani::assume(power >= 993 && power <= 1_053);
    let bands = bands(bottom, f64::from_bits(power << 52), 3);
    assert!(bands.band_of(low) <= bands.band_of(high));
    kani::cover!((bands.band_of(low) == 0) & (bands.band_of(high) == 2), "two heights far apart");
}
