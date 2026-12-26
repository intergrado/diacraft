//! How far a watched run may go after some of the window's time.

use std::time::Duration;

use super::{LONGEST_PASS, Pace, RATES, came_to};

#[test]
fn the_run_comes_as_far_as_the_pace_says() {
    assert!((came_to(100.0, 60.0, Duration::from_millis(100), 0.0) - 106.0).abs() < 1e-9);
}

#[test]
fn a_window_that_was_not_drawn_for_a_while_does_not_jump() {
    let far = came_to(0.0, 60.0, Duration::from_secs(3_600), 0.0);
    assert!((far - 60.0 * LONGEST_PASS.as_secs_f64()).abs() < 1e-9);
}

#[test]
fn a_stretch_with_no_event_is_watched_for_half_a_second() {
    // The last event is an hour on: the clock is brought to half a second before it.
    assert!((came_to(0.0, 1.0, Duration::ZERO, 3_600.0) - 3_599.5).abs() < 1e-9);
    assert!((came_to(0.0, 3_600.0, Duration::ZERO, 36_000.0) - 34_200.0).abs() < 1e-9);
}

#[test]
fn fast_has_no_rate_and_watch_has_the_rate_of_its_place() {
    let fast = Pace::default();
    assert_eq!((fast.rate(), fast.moves_dots()), (None, false));
    for (at, seconds) in RATES.iter().enumerate() {
        let watched = Pace { watching: true, at, dots: true };
        assert_eq!(watched.rate(), Some(f64::from(u32::try_from(*seconds).unwrap())));
        assert!(watched.moves_dots());
    }
    assert!(!Pace { watching: true, at: 0, dots: false }.moves_dots());
}
