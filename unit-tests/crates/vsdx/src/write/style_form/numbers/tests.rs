//! The numbers of the styles of a drawing in its file.

use std::sync::Arc;

use diacraft_doc::{Document, Style};

use super::in_the_file;

const ROOT: (u32, &str) = (0, "No Style");

fn drawing(held: &[(u32, &str)]) -> Document {
    let mut doc = Document::empty();
    for (id, name) in held {
        doc.styles.push(Arc::new(Style { id: *id, name: Some(Arc::from(*name)), name_u: Some(Arc::from(*name)), ..Style::default() }));
    }
    doc
}

fn numbers(doc: &[(u32, &str)], base: &[(u32, &str)]) -> Vec<u32> {
    in_the_file(&drawing(doc), Some(&drawing(base))).unwrap()
}

#[test]
fn a_style_under_a_number_of_another_name_gets_one_from_seven_and_the_others_keep_theirs() {
    let old = [ROOT, (1, "Own 1"), (2, "Own 2"), (3, "Own 3")];
    assert_eq!(numbers(&old, &old), [0, 7, 8, 9]);
    assert_eq!(in_the_file(&drawing(&old), None), Some(vec![0, 7, 8, 9]), "a file made whole");
    assert_eq!(numbers(&[ROOT, (1, "Theme"), (2, "Own 1")], &[]), [0, 6, 7]);
    let more = [ROOT, (1, "Own 1"), (2, "Own 2"), (3, "Own 3"), (4, "Own 4"), (5, "Own 5"), (6, "Own 6"), (7, "Theme")];
    assert_eq!(numbers(&more, &more), [0, 8, 9, 10, 11, 5, 6, 7]);
    // The names with numbers of their own.
    let reserved = [ROOT, (1, "Text Only"), (2, "None"), (3, "Normal"), (4, "Guide"), (6, "Theme"), (7, "Own")];
    assert_eq!(numbers(&reserved, &reserved), [0, 1, 2, 3, 4, 6, 7]);
    assert_eq!(numbers(&[ROOT, (1, "Normal"), (2, "Guide"), (3, "Own")], &[]), [0, 3, 4, 7]);
}

#[test]
fn a_style_keeps_the_number_that_the_file_has_for_it_whatever_was_added_or_deleted() {
    let file = [ROOT, (7, "Own 1"), (8, "Own 2"), (9, "Own 3")];
    assert_eq!(numbers(&[ROOT, (1, "Own 1"), (2, "Own 2"), (3, "Own 3")], &file), [0, 7, 8, 9]);
    assert_eq!(numbers(&[ROOT, (1, "Own 1"), (3, "Own 3")], &file), [0, 7, 9], "one deleted");
    // A new style of the drawing has the number 7 there, which is another's in the file, and the next save finds it under the one it was given.
    let grown = [ROOT, (1, "Own 1"), (2, "Own 2"), (3, "Own 3"), (7, "New")];
    assert_eq!(numbers(&grown, &file), [0, 7, 8, 9, 10], "one added");
    assert_eq!(numbers(&grown, &[ROOT, (7, "Own 1"), (8, "Own 2"), (9, "Own 3"), (10, "New")]), [0, 7, 8, 9, 10], "saved again");
    assert_eq!(numbers(&[ROOT, (2, "Own 2"), (3, "Own 3"), (7, "New")], &file), [0, 8, 9, 7], "one deleted and one added");
    assert_eq!(numbers(&[ROOT, (1, "Other"), (2, "Own 2"), (3, "Own 3")], &file), [0, 7, 8, 9], "one given another name");
}

#[test]
fn the_styles_beside_the_theme_are_no_ones_number() {
    let file = [ROOT, (6, "Theme"), (7, "Own 1"), (3, "Normal"), (1, "Text Only"), (2, "None")];
    assert_eq!(numbers(&[ROOT, (1, "Theme"), (2, "Own 1")], &file), [0, 6, 7]);
    assert_eq!(numbers(&[ROOT, (1, "Theme"), (2, "Other"), (3, "New")], &file), [0, 6, 7, 8]);
}

#[test]
fn styles_of_one_name_are_told_apart_by_their_order() {
    let file = [ROOT, (7, "Same"), (8, "Same"), (9, "Same")];
    assert_eq!(numbers(&[ROOT, (1, "Same"), (2, "Same"), (9, "Same")], &file), [0, 7, 8, 9]);
    let full = [ROOT, (1, "Own"), (u32::MAX, "Last")];
    assert_eq!(in_the_file(&drawing(&full), None), None, "no number is left");
}
