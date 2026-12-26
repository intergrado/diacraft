use super::band::{band_of, phase_band_inches};
use crate::stencil::Units;

#[test]
fn a_held_number_that_is_not_finite_is_no_band_at_any_scale() {
    // Kani's counterexample: at k = f64::MAX / 2 four inches of paper are an infinity of drawing units, and a held infinity was within the limits.
    for k in [f64::MAX / 2.0, 6.497_984e307, 96.0, 1.0] {
        for held in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            for units in [Units::Us, Units::Metric] {
                let band = band_of(Some(held), k, units);
                assert_eq!(band.to_bits(), (phase_band_inches(units) * k).to_bits(), "{held} {k}");
                assert!(band.is_finite(), "{held} {k}");
            }
        }
    }
    // A held band within the limits is kept, and one past them is not, as before.
    assert_eq!((band_of(Some(1.0), 1.0, Units::Us), band_of(Some(5.0), 1.0, Units::Us), band_of(None, 2.0, Units::Us)), (1.0, 0.25, 0.5));
    // The usual band is 0.25 inch in US units and 5 mm in a metric drawing.
    assert_eq!((phase_band_inches(Units::Us), phase_band_inches(Units::Metric)), (0.25, 5.0 / 25.4));
}
