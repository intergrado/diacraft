use std::collections::HashSet;
use std::fmt::Debug;

use super::*;

/// Every item goes to its word and back, in any letter case and with blanks round it, and no two items share a word.
fn there_and_back<T: Word + PartialEq + Debug>(first: T, count: usize) {
    assert_eq!((T::FIRST, T::ITEMS.first(), T::ITEMS.len()), (first, Some(&first), count));
    let mut seen = HashSet::new();
    for item in T::ITEMS {
        let word = item.word();
        assert!(seen.insert(word), "{word} is said by two items");
        for text in [word.to_owned(), word.to_uppercase(), word.to_lowercase(), format!(" {word}\t")] {
            assert_eq!(T::read(&text), Some(*item), "{text}");
        }
    }
    for no in ["", " ", "Nothing of the kind", "None;Default"] {
        assert_eq!(T::read(no), None, "{no}");
    }
}

#[test]
fn every_word_of_a_kind_row_goes_to_its_item_and_back() {
    there_and_back(Task::Plain, 9);
    there_and_back(Repeats::No, 4);
    there_and_back(Position::Start, 6);
    there_and_back(Trigger::None, 13);
    there_and_back(Boundary::Default, 4);
    there_and_back(Gateway::Exclusive, 6);
    there_and_back(LinkKind::Sequence(Condition::None), 3);
    there_and_back(Condition::None, 3);
    there_and_back(Direction::None, 3);
}

#[test]
fn a_gateway_that_waits_for_an_event_shares_the_word_of_the_exclusive_one() {
    assert_eq!(Gateway::EventBased.word(), Gateway::Exclusive.word());
    assert_eq!(Gateway::read("Exclusive"), Some(Gateway::Exclusive));
}

#[test]
fn a_data_association_shares_the_word_of_the_association() {
    assert_eq!(LinkKind::Data.word(), LinkKind::Association(Direction::One).word());
    assert_eq!(LinkKind::read("Association"), Some(LinkKind::Association(Direction::None)));
}

#[test]
fn a_task_with_the_word_abstract_is_a_plain_one() {
    assert_eq!(Task::read("abstract"), Some(Task::Plain));
}
