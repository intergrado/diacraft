use super::*;

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

/// The words of `note` as one sentence.
fn sentence(note: &Note) -> Option<String> {
    parts(note).map(|parts| parts.whole())
}

/// Every class has a sentence of its own, with every brace filled, for one and for several.
#[test]
fn every_class_the_reader_counts_has_its_words() {
    for class in CLASSES {
        for count in [1, 3] {
            let words = sentence(&note(class, count, &["Case"])).unwrap_or_else(|| panic!("{class} has no words"));
            assert!(!words.contains(['{', '}']) && words.ends_with('.'), "{class}: {words}");
            assert!(class == report::MACROS_LEFT_OUT || words.starts_with(&count.to_string()), "{class}: {words}");
        }
    }
    assert_eq!(sentence(&note("drawio_link_dropped", 1, &[])), None);
}

#[test]
fn a_sentence_counts_and_names_what_was_left_out() {
    let words = |class: &str, count: u64, cases: &[&str]| sentence(&note(class, count, cases)).unwrap();
    assert_eq!(
        words(report::PART_LEFT_OUT, 2, &["PrintSetup", "EventList"]),
        "2 parts of the file that a new drawing has no place for are left out (PrintSetup, EventList)."
    );
    assert_eq!(words(report::PICTURE_LEFT_OUT, 1, &["MetaFile"]), "1 picture or object of a kind DiaCraft does not read is not shown (MetaFile).");
    assert_eq!(words(report::MASTER_MISSING, 1, &["9"]), "1 shape of a master that the file does not hold is read as plain.");
}

#[test]
fn the_first_sentence_says_what_was_opened_and_that_the_file_stays() {
    assert_eq!(opened("a.vdx").unwrap(), "a.vdx was opened as a new drawing. Save asks for a new file, and a.vdx stays as it is.");
    assert!(opened("a.VSX").unwrap().contains("a new stencil"));
    assert!(opened("a.vtx").unwrap().contains("a new drawing"));
    assert_eq!(opened("a.drawio"), None);
}
