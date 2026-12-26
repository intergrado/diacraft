use super::{KEYS, key_at};

#[test]
fn the_places_are_numbered_one_to_nine_then_zero_one_to_zero_nine_then_zero_a_to_zero_z() {
    let at = [0, 8, 9, 17, 18, 43].map(key_at);
    assert_eq!(at, ["1", "9", "01", "09", "0A", "0Z"].map(Some));
    assert_eq!((key_at(44), key_at(63)), (None, None));
}

/// No two places have one key, and no key is the start of another, for every place up to 64.
#[test]
fn no_key_is_another_or_the_start_of_another() {
    for (place, key) in KEYS.iter().enumerate() {
        for (other, longer) in KEYS.iter().enumerate() {
            assert!(place == other || !longer.starts_with(key), "{key} and {longer}");
        }
    }
}
