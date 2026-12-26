//! The decimal and grouping marks that a formula writes a number with, held to CLDR's (the data `craft-i18n` carries) for every language of the Language dialog
//! ("any other language of the Language dialog takes the marks CLDR gives for it").

use std::collections::BTreeSet;

use craft_i18n::{Digits, Format, Region};
use diacraft_calc::test_support::{locale_marks, locale_marks_of_lcid};
use diacraft_doc::lang;

/// The marks CLDR gives the language `primary` in the digits 0 to 9: the first and the last of the marks of a number that has both. The narrow space it writes to group
/// the thousands of some languages counts as the space that does not break a line, which DiaCraft writes for all of them.
fn cldr_marks(primary: &str) -> (char, char) {
    let written = Format::new(&Region::from_tag(primary), Digits::Latin).number(1_234_567.5, 1);
    let marks: Vec<char> = written.chars().filter(|c| !c.is_ascii_digit() && !matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}')).collect();
    let spaced = |c: char| if c == '\u{202f}' { '\u{a0}' } else { c };
    (marks.last().copied().map_or('.', spaced), marks.first().copied().map_or(',', spaced))
}

#[test]
fn every_language_of_the_language_dialog_takes_the_marks_cldr_gives_it() {
    let primaries: BTreeSet<&str> = lang::known().iter().filter_map(|tag| tag.split('-').next()).collect();
    assert!(primaries.len() > 100, "the dialog's list was read: {} languages", primaries.len());
    let wrong: Vec<String> = primaries
        .into_iter()
        .filter(|primary| locale_marks(primary) != cldr_marks(primary))
        .map(|primary| format!("{primary}: {:?}, CLDR gives {:?}", locale_marks(primary), cldr_marks(primary)))
        .collect();
    assert!(wrong.is_empty(), "{} languages differ from CLDR:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_tag_of_the_language_dialog_reads_the_same_by_its_number() {
    let mut wrong = Vec::new();
    let mut numbered = 0;
    for tag in lang::known() {
        let Some(number) = lang::parse(tag).ok().and_then(|parsed| lang::to_lcid(&parsed)) else { continue };
        numbered += 1;
        if locale_marks(tag) != locale_marks_of_lcid(number) {
            wrong.push(format!("{tag} ({number}): {:?} by the tag, {:?} by the number", locale_marks(tag), locale_marks_of_lcid(number)));
        }
    }
    assert!(numbered > 300, "the dialog's tags have numbers: {numbered}");
    assert!(wrong.is_empty(), "{} tags differ:\n{}", wrong.len(), wrong.join("\n"));
}
