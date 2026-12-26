use diacraft_engine::diff::GROUPS;

use super::*;

#[test]
fn every_filter_word_of_the_engine_is_in_the_table() {
    for group in GROUPS {
        assert!(GROUP_WORDS.contains(&group.words()), "{}", group.words());
    }
    // The pane shows the word that stands at a group's place in the table.
    assert_eq!(GROUP_WORDS, GROUPS.map(|group| group.words()));
}
