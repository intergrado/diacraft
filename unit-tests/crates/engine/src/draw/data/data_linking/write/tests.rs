use super::*;

/// The values a `GUARD` kept are counted in the words that are said for none, one, two and a thousand.
#[test]
fn the_guarded_values_are_said_for_each_count() {
    assert_eq!(guarded_note(0), None);
    assert_eq!(guarded_note(1).unwrap(), "1 guarded value is left");
    assert_eq!(guarded_note(2).unwrap(), "2 guarded values are left");
    assert_eq!(guarded_note(1_000).unwrap(), "1000 guarded values are left");
}
