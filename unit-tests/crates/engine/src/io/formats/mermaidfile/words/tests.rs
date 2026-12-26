use diacraft_mermaid::notes::class;

use super::{opened, parts};
use crate::import::Note;

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

/// The words of `note` as one sentence.
fn sentence(note: &Note) -> Option<String> {
    parts(note).map(|parts| parts.whole())
}

#[test]
fn every_class_has_a_sentence_for_one_and_for_more() {
    for class in class::ALL {
        for count in [1, 3] {
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no words"));
            assert!(said.ends_with('.') && !said.contains("mermaid_") && !said.contains("{"), "{said}");
            assert!(class == class::LAYOUT_REFUSED || said.starts_with(&count.to_string()), "{said}");
        }
    }
    assert_eq!(sentence(&note("dot_label_cut", 1, &[])), None);
}

#[test]
fn every_class_of_a_sequence_diagram_has_a_sentence_for_one_and_for_more() {
    for class in class::SEQUENCE {
        for count in [1, 3] {
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no words"));
            assert!(said.ends_with('.') && !said.contains("mermaid_") && !said.contains("{"), "{said}");
            assert!(said.starts_with(&count.to_string()), "{said}");
        }
    }
}

#[test]
fn every_class_of_a_class_diagram_has_a_sentence_for_one_and_for_more() {
    for class in class::CLASS_DIAGRAM {
        for count in [1, 3] {
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no words"));
            assert!(said.ends_with('.') && !said.contains("mermaid_") && !said.contains("{"), "{said}");
            assert!(said.starts_with(&count.to_string()), "{said}");
        }
    }
}

#[test]
fn a_refused_layout_of_a_class_diagram_speaks_of_its_classes() {
    let rows = sentence(&note(class::LAYOUT_REFUSED, 1, &["classes: it is too large."])).unwrap();
    assert_eq!(rows, "The classes are not laid out, and stand in rows: it is too large.");
    let fit = sentence(&note(class::LAYOUT_REFUSED, 1, &["class page: it is too large."])).unwrap();
    assert_eq!(fit, "The page is not fitted round the class diagram: it is too large.");
}

#[test]
fn the_arrow_sentence_names_the_arrows_of_either_diagram() {
    assert_eq!(sentence(&note(class::ARROW_APPROXIMATED, 2, &["-x", "--x"])).unwrap(), "2 arrows are drawn as similar ones (-x, --x).");
    let refused = sentence(&note(class::LAYOUT_REFUSED, 1, &["page: it is too large."])).unwrap();
    assert_eq!(refused, "The page is not fitted round the sequence diagram: it is too large.");
}

#[test]
fn a_sentence_counts_and_names() {
    assert_eq!(sentence(&note(class::CLICK_IGNORED, 1, &["A"])).unwrap(), "1 click action is left out (A).");
    assert_eq!(sentence(&note(class::SUBGRAPHS_UNFRAMED, 2, &["one", "two"])).unwrap(), "2 subgraphs are drawn without their frames (one, two).");
    let refused = "The flowchart is not laid out, and its shapes stand in rows";
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &["it is too large."])).unwrap(), format!("{refused}: it is too large."));
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &[])).unwrap(), format!("{refused}."));
}

#[test]
fn the_card_says_that_no_save_writes_the_file() {
    assert!(opened("flow.MMD").unwrap().contains("flow.MMD stays as it is"));
    assert_eq!(opened("flow.dot"), None);
}
