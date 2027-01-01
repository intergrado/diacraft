use diacraft_dot::Notes;

use super::*;
use crate::import::Imported;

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
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no sentence"));
            assert!(said.ends_with('.') && !said.ends_with(".."), "{said}");
            assert!(said.split_whitespace().count() <= 30, "{said}");
            assert!(!said.contains("dot_"), "{said}");
        }
    }
    assert_eq!(sentence(&note("drawio_no_pages", 1, &[])), None);
}

#[test]
fn a_sentence_counts_and_names_its_cases() {
    assert_eq!(
        sentence(&note(class::CLUSTERS_UNFRAMED, 2, &["cluster_x", "y"])).unwrap(),
        "2 clusters are drawn without their frames (cluster_x, y)."
    );
    assert_eq!(sentence(&note(class::SHAPE_APPROXIMATED, 1, &["hexagon"])).unwrap(), "1 node has a shape that is drawn as a simpler one (hexagon).");
    assert_eq!(sentence(&note(class::GRAPHS_IGNORED, 1, &[])).unwrap(), "1 more graph in the file is not opened.");
}

#[test]
fn the_reason_a_layout_was_refused_stands_with_its_class() {
    let mut notes = Notes::default();
    notes.add(class::EXTERNAL_IGNORED, "image");
    notes.add(class::CLUSTERS_UNFRAMED, "c");
    let imported = Imported::of_notes("a\nb.gv", &notes, Some((class::LAYOUT_REFUSED, "the page holds too many shapes.")));
    assert_eq!(
        imported.notes.iter().map(|note| note.class.as_str()).collect::<Vec<_>>(),
        [class::CLUSTERS_UNFRAMED, class::LAYOUT_REFUSED, class::EXTERNAL_IGNORED]
    );
    assert!(!imported.name.contains('\n'));
    let said = sentence(&imported.notes[1]).unwrap();
    assert_eq!(said, "The graph is not laid out, and its shapes stand in rows: the page holds too many shapes.");
    let alone = sentence(&imported.without_cases().notes[1]).unwrap();
    assert_eq!(alone, "The graph is not laid out, and its shapes stand in rows.");
}
