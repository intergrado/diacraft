use super::*;

#[test]
fn a_mirrored_side_takes_the_pin_from_the_other_edge_and_the_middle_stays() {
    for (pin, size) in [(0.0, 2.0), (0.5, 2.0), (2.0, 2.0), (-1.0, 4.0), (3.0, 2.0)] {
        assert_eq!(laid_local_pin(pin, size, false).to_bits(), pin.to_bits(), "no mirror: {pin} of {size}");
        assert!((laid_local_pin(pin, size, true) - (size - pin)).abs() < 1e-12, "mirrored: {pin} of {size}");
    }
    assert!((laid_local_pin(1.25, 2.5, true) - 1.25).abs() < 1e-12, "the middle");
}
