use super::*;

/// An angle in twentieths of a degree over two turns either way, dragged at four distances from the pin, comes to the step of that distance that is nearest to it.
#[test]
fn a_turn_comes_to_the_step_of_its_distance() {
    for (points_from_pin, step) in [(50.0, 15.0), (150.0, 5.0), (250.0, 1.0), (400.0, 0.1)] {
        for twentieth in -14_400..=14_400_i32 {
            let raw = f64::from(twentieth) / 20.0;
            let found = stepped(raw, points_from_pin);
            let what = format!("{raw} degrees at {points_from_pin} points: {found}");
            assert!(-180.0 < found && found <= 180.0, "{what}");
            let steps = found / step;
            assert!((steps - steps.round()).abs() < 1.0e-6, "{what}, no whole number of {step}");
            let off = (found - raw).rem_euclid(360.0);
            assert!(off.min(360.0 - off) <= step / 2.0 + 1.0e-6, "{what}, not the nearest");
        }
    }
}

#[test]
fn an_angle_that_is_none_turns_nothing() {
    for raw in [f64::NAN, f64::INFINITY, 1.0e305] {
        assert_eq!(stepped(raw, 50.0), 0.0, "{raw}");
    }
    assert_eq!(stepped(-1.0e-9, 400.0), 0.0, "a hair under none");
    assert_eq!(stepped(-180.0, 50.0), 180.0);
    assert_eq!(stepped(47.0, f64::NAN), 47.0, "a distance that is none counts as a far one");
}
