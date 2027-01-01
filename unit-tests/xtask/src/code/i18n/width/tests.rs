//! The width of a title or a description as a result of a search counts it.

use super::width_units;

#[test]
fn a_full_width_character_counts_two_and_every_other_one() {
    for (text, units) in [("", 0), ("ab é", 4), ("日本語", 6), ("ＡＢ", 4), ("カタカナ", 8), ("한글", 4), ("。、", 4), ("a中b", 4)] {
        assert_eq!(width_units(text), units, "{text}");
    }
}
