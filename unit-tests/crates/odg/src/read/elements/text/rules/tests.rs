use super::TextRules;

/// The three rules that tell the two readings apart; the fourth, the style that a shape names, is asked where the shape's own style is made.
#[test]
fn the_rules_of_0_3_0_are_told_from_those_of_this_program() {
    let (now, then) = (TextRules::default(), TextRules::Of030);
    assert_eq!((now.share_of(40.0, 12.0), then.share_of(40.0, 12.0)), (40.0, 12.0));
    assert_eq!((now.empty_line_is_with_the_letters(), then.empty_line_is_with_the_letters()), (false, true));
    assert_eq!([true, false].map(|alone| (now.takes_asian_alone(alone), then.takes_asian_alone(alone))), [(true, false), (false, false)]);
}
