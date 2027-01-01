use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::TextPart;

use super::rows_of;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

#[test]
fn a_range_names_the_rows_its_characters_stand_on_and_an_empty_one_names_none() {
    let parts =
        [TextPart::Cp(1), chars("ab"), TextPart::Fld { ix: 0, text: Arc::from("cd") }, TextPart::Cp(2), chars("ef"), TextPart::Cp(3), chars("gh")];
    let rows = |ranges: &[(usize, usize)], shown: bool| rows_of(&parts, ranges, shown);
    assert_eq!(rows(&[(0, 1)], false), BTreeSet::from([1]));
    assert_eq!(rows(&[(1, 3)], false), BTreeSet::from([1, 2]));
    // The fields count only where the text is read as it is shown.
    assert_eq!(rows(&[(4, 6)], false), BTreeSet::from([3]));
    assert_eq!(rows(&[(4, 6)], true), BTreeSet::from([2]));
    assert_eq!(rows(&[(0, 1), (5, 6)], false), BTreeSet::from([1, 3]));
    assert_eq!(rows(&[(2, 2)], false), BTreeSet::new());
}
