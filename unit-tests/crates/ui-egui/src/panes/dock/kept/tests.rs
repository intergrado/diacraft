use super::docks_prefs::MOST;
use super::*;

/// Every tenth of a point up to the largest size that is read comes back as it was written: a start that changes nothing writes the settings it read.
#[test]
fn a_size_of_whole_tenths_is_kept_as_it_was_read() {
    for tenth in 0..=200_000_u32 {
        let written = f64::from(tenth) / 10.0;
        assert_eq!(tenths(written as f32), written);
    }
    assert_eq!(tenths(20_000.0), MOST, "the last of them is the largest size that is read");
}

#[test]
fn a_size_that_is_none_is_kept_as_nothing() {
    for none in [f32::NAN, f32::NEG_INFINITY, -4.0, 0.04] {
        assert_eq!(tenths(none), 0.0, "{none}");
    }
}
