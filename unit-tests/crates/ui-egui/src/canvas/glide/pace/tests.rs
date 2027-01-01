use super::*;

#[test]
fn the_way_is_quick_at_first_and_slow_at_the_end_and_never_turns_back() {
    assert_eq!((along(0.0), along(1.0)), (0.0, 1.0));
    assert!((along(0.5) - 0.875).abs() < 1e-12);
    let places: Vec<f64> = (0..=100).map(|i| along(f64::from(i) / 100.0)).collect();
    let steps: Vec<f64> = places.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(steps.iter().all(|step| *step > 0.0), "always on");
    assert!(steps.windows(2).all(|pair| pair[1] < pair[0]), "each step shorter than the one before it");
    assert_eq!((along(-3.0), along(7.0), along(f64::INFINITY)), (0.0, 1.0, 1.0), "held to the way");
}

#[test]
fn the_share_of_the_time_ends_at_one() {
    assert_eq!(share(Duration::ZERO), 0.0);
    assert!((share(LASTS / 4) - 0.25).abs() < 1e-9);
    assert_eq!(share(LASTS * 9), 1.0);
}
