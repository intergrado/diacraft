use super::*;

/// A class past the bits of the set is put in as none and is never found (a class past `u32::MAX` must not be taken for bit 31, which no word names, and found there).
#[test]
fn a_class_past_the_bits_of_the_set_is_never_put_in_or_found() {
    let mut set = Classes::default();
    for class in [32, 64, usize::MAX / 2, usize::MAX] {
        set.add(class);
        assert!(!set.has(class), "{class}");
    }
    assert!(set.is_empty() && !set.has(31usize));
    set.add(31usize);
    assert!(set.has(31usize) && !set.has(usize::MAX));
    set.add(Class::DocumentData);
    assert_eq!(set.words(), vec!["document data".to_owned()]);
}

/// Each word the `.odg` writer names a class of carried data by has a class of the vocabulary: a word with none would be left out of the note without a word.
#[test]
fn every_class_word_of_the_odg_writer_has_a_class() {
    for word in diacraft_odg::CARRIED_WORDS {
        assert!(plain(word).is_some(), "{word}");
    }
    assert!(matches!(plain("diagram validation"), Some(Class::DocumentData)));
}
