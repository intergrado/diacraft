use super::weight;

#[test]
fn a_font_weight_is_whole_from_1_to_1000() {
    assert_eq!(weight("1", 400).unwrap(), 1, "the least");
    assert_eq!(weight("1000", 400).unwrap(), 1000, "the largest");
    assert_eq!(weight("450.5", 400).unwrap(), 450, "a fraction is cut to whole");
    for outside in ["0.9", "0", "-1", "1001", "1e9", "nan"] {
        assert!(weight(outside, 400).is_err(), "{outside}");
    }
}
