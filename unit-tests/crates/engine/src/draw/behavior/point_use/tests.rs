use super::*;

#[test]
fn the_two_flags_are_read_beside_the_others_and_the_one_that_ignores_the_points_goes_first() {
    for held in [0, 1, 2, 4, 8, 16, 128, 135] {
        assert_eq!(PointUse::from_flags(held), PointUse::Free, "{held}");
    }
    for held in [32, 33, 34, 160, 161, 96, 255] {
        assert_eq!(PointUse::from_flags(held), PointUse::Ignored, "{held}");
    }
    for held in [64, 65, 192, 193] {
        assert_eq!(PointUse::from_flags(held), PointUse::Only, "{held}");
    }
}
