use super::*;

#[test]
fn the_lists_diacraft_carries_are_there_at_first() {
    let lists = Exceptions::default();
    for word in ["CDs", "IDs", "PCs", "iOS", "vCPU", "GHz", "IPv"] {
        assert!(lists.keeps_capitals(word), "{word}");
    }
    for word in ["ids", "TWo", "hELLO", ""] {
        assert!(!lists.keeps_capitals(word), "{word:?}");
    }
    let carried = TWO_CAPITALS.len() + SMALL_BEFORE_CAPITALS.len() + TECHNICAL.len();
    assert_eq!((lists.initial_caps().count(), lists.first_letter().count()), (carried, ABBREVIATIONS.len()), "no entry stands twice");
}

#[test]
fn an_abbreviation_is_known_in_any_letters_and_with_or_without_its_stop() {
    let lists = Exceptions::with(&[], &["Abb.".into(), "bzw".into()]);
    for word in ["e.g.", "E.g.", "Mr.", "abb.", "ABB.", "bzw."] {
        assert!(lists.is_abbreviation(word), "{word}");
    }
    for word in ["end.", ".", ""] {
        assert!(!lists.is_abbreviation(word), "{word:?}");
    }
}

#[test]
fn the_entries_of_the_person_come_beside_the_carried_ones() {
    let lists = Exceptions::with(&["XYz".into()], &[]);
    assert!(lists.keeps_capitals("XYz") && lists.keeps_capitals("IDs"));
    assert!(!Exceptions::default().keeps_capitals("XYz"));
}
