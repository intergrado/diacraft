//! The filter of the language list: every word of it is in the name or the tag, in any order and case.

use super::*;

/// The tags a list filtered by `filter` holds.
fn listed(filter: &str) -> Vec<String> {
    list_languages(&Ask { editing: &[], document: &[], filter: Some(filter), only_document: false }).iter().map(|e| e.tag.to_string()).collect()
}

#[test]
fn every_word_of_the_filter_is_in_the_name_or_the_tag_in_any_order() {
    let french = listed("french canada");
    assert!(french.contains(&"fr-CA".to_owned()), "{french:?}");
    assert!(french.iter().all(|tag| tag.ends_with("-CA")), "{french:?}");
    assert_eq!(listed("canada french"), french);
    assert_eq!(listed("  CANADA \t French "), french);
}

#[test]
fn a_word_of_the_tag_and_a_word_of_the_name_may_stand_together() {
    let found = listed("CA fr");
    assert!(found.contains(&"fr-CA".to_owned()), "{found:?}");
    assert!(!found.contains(&"fr-FR".to_owned()), "{found:?}");
}

#[test]
fn a_word_no_entry_holds_keeps_none() {
    assert!(listed("zz").is_empty(), "{:?}", listed("zz"));
    assert!(listed("french zz").is_empty());
}

#[test]
fn no_words_keep_every_language() {
    assert_eq!(listed("").len(), listed("   ").len());
    assert!(listed("").len() > 400);
}
