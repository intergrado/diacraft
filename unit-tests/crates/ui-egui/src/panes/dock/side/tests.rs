use super::*;

#[test]
fn every_side_is_found_by_its_word_and_has_a_place_of_its_own() {
    for (place, side) in Side::ALL.into_iter().enumerate() {
        assert_eq!(Side::from_word(side.word()), Some(side));
        assert_eq!(side.index(), place);
    }
    assert_eq!(Side::from_word("middle"), None);
    assert!(Side::Left.is_upright() && Side::Right.is_upright() && !Side::Top.is_upright() && !Side::Bottom.is_upright());
}
