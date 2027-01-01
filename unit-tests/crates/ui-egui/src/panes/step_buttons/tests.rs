//! A percentage steps by one and stops at both ends.

use super::*;

#[test]
fn a_percentage_steps_by_one_and_stops_at_nothing_and_at_all() {
    assert_eq!(stepped(0.0, Step::Up), 1.0);
    assert_eq!(stepped(1.0, Step::Down), 0.0);
    assert_eq!(stepped(0.0, Step::Down), 0.0, "no step below nothing");
    assert_eq!(stepped(100.0, Step::Up), 100.0, "no step above all");
    assert_eq!(stepped(99.5, Step::Up), 100.0, "a step past the end lands on it, not on 100.5");
    assert_eq!(stepped(0.5, Step::Down), 0.0);
}

#[test]
fn a_step_is_a_clean_number_of_hundredths() {
    assert_eq!(stepped(30.000000000000004, Step::Up), 31.0);
    assert_eq!(stepped(12.34, Step::Up), 13.34);
}

#[test]
fn the_buttons_are_live_while_there_is_room_to_step() {
    assert_eq!(room(0.0), (false, true));
    assert_eq!(room(50.0), (true, true));
    assert_eq!(room(100.0), (true, false));
}

/// Every percentage in hundredths goes one up and one down, to the last bit, but at the two ends.
#[test]
fn every_percentage_in_hundredths_steps_by_one() {
    let percent = |hundredths: u32| f64::from(hundredths) / 100.0;
    for at in 0..=10_000_u32 {
        assert_eq!(stepped(percent(at), Step::Up), percent((at + 100).min(10_000)), "up from {}", percent(at));
        assert_eq!(stepped(percent(at), Step::Down), percent(at.saturating_sub(100)), "down from {}", percent(at));
    }
}
