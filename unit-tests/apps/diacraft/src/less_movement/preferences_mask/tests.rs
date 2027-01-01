use super::*;

#[test]
fn the_bit_of_the_animations_is_a_wish_only_where_it_is_there_and_clear() {
    // The value a new account has, and the same with "Animation effects" off.
    assert!(!turns_animations_off(&[0x9E, 0x1E, 0x07, 0x80, 0x12, 0x00, 0x00, 0x00]));
    assert!(turns_animations_off(&[0x9E, 0x1E, 0x07, 0x80, 0x10, 0x00, 0x00, 0x00]));
    assert!(!turns_animations_off(&[]), "no value is no wish");
    assert!(!turns_animations_off(&[0x9E, 0x1E, 0x07, 0x80]), "and neither is a short one");
}
