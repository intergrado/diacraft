use super::*;

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

/// The words of `note` as one sentence.
fn sentence(note: &Note) -> Option<String> {
    parts(note).map(|parts| parts.whole())
}

#[test]
fn every_class_the_reader_counts_has_a_sentence_for_one_and_for_more() {
    for class in class::ALL {
        for count in [1, 2] {
            let alone = sentence(&note(class, count, &[])).unwrap();
            assert!(alone.ends_with('.') && !alone.contains("()") && !alone.contains(": ."), "{alone}");
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no sentence"));
            assert!(said.ends_with('.') && !said.ends_with(".."), "{said}");
            assert!(said.split_whitespace().count() <= 30, "{said}");
            assert!(!said.contains("graphml_"), "{said}");
        }
    }
    assert_eq!(sentence(&note("drawio_no_pages", 1, &[])), None);
}

#[test]
fn a_sentence_counts_and_names_its_cases() {
    assert_eq!(sentence(&note(class::GROUP_OPENED, 1, &["Team"])).unwrap(), "1 closed group is drawn open, with its members (Team).");
    assert_eq!(sentence(&note(class::GRAPHS_PAGED, 2, &[])).unwrap(), "2 more graphs in the file have a page each.");
    let why = "the page would be larger than a page may be.";
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &[why])).unwrap(), format!("DiaCraft could not arrange the whole drawing: {why}"));
}
