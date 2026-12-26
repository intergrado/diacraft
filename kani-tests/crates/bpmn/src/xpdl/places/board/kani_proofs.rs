//! The units of a package, for every number a file can hold.

use super::{Number, USUAL_UNITS, units};

/// Any number of units to a millimetre, or none: those to an inch are a number from 1 to 10,000, the file's own where it gives as many, and else the usual ones.
#[kani::proof]
#[kani::unwind(12)]
fn the_units_of_an_inch_are_the_files_in_range_and_else_the_usual_ones() {
    let per_millimeter: f64 = kani::any();
    let (found, said) = units(Number::Is(per_millimeter));
    assert!((1.0..=10_000.0).contains(&found));
    let is_used = said == "file";
    // An inch of 1 to 10,000 units has millimetres of 0.03937 to 393.7008 of them.
    if per_millimeter >= 0.0394 && per_millimeter <= 393.7 {
        assert!(is_used && found > per_millimeter);
    }
    if !(per_millimeter > 0.0393 && per_millimeter < 393.8) {
        assert!(!is_used);
    }
    if !is_used {
        assert_eq!(found.to_bits(), USUAL_UNITS.to_bits());
    }
    for none in [Number::Missing, Number::Unusable] {
        assert_eq!(units(none).0.to_bits(), USUAL_UNITS.to_bits());
    }
    kani::cover!(is_used, "the file's own");
    kani::cover!(per_millimeter.is_nan(), "no number");
    kani::cover!(per_millimeter > 393.8, "too many");
}
