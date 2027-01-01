//! What passes in a piece of text: names, addresses and names of files.

use std::collections::BTreeSet;

use super::{British, describe, names, of_line};

fn words(text: &str, names: &[&str]) -> Vec<String> {
    let names: BTreeSet<String> = names.iter().map(|name| (*name).to_owned()).collect();
    of_line(1, text, &names).into_iter().map(|british| british.word).collect()
}

#[test]
fn a_finding_says_the_file_the_line_and_the_word_to_write() {
    let found = of_line(7, "Choose a colour.", &BTreeSet::new());
    assert_eq!(found, [British { line: 7, word: "colour".into(), write: "color".into() }]);
    assert_eq!(describe("help/tips.tsv", &found[0]), "help/tips.tsv:7: \"colour\" is British spelling: write \"color\"");
}

#[test]
fn a_name_passes_where_it_stands_whole() {
    let crops = ["Field and Fibre Crops"];
    assert!(words("Open Field and Fibre Crops, then Field and Fibre Crops again.", &crops).is_empty());
    assert_eq!(words("A fibre of Field and Fibre Crops", &crops), ["fibre"]);
    assert_eq!(words("Field and Fibre Cropshare", &crops), ["Fibre"], "the name is a part of another word");
}

#[test]
fn an_address_and_the_name_of_a_file_pass_and_the_end_of_a_sentence_does_not_make_one() {
    for text in ["drawio.com/docs/points-customise/", "See colour.rs.", "https://example.org/grey"] {
        assert!(words(text, &[]).is_empty(), "{text}");
    }
    assert_eq!(words("It is grey. Colour-blind readers (labelled).", &[]), ["grey", "Colour", "labelled"]);
}

#[test]
fn the_names_of_the_index_that_hold_a_british_word_are_those_of_more_than_one_word() {
    let found = names(&crate::root()).unwrap();
    assert!(found.contains("Field and Fibre Crops") && found.contains("Cloud Specialised Services"), "{found:?}");
    assert!(found.iter().all(|name| name.contains(' ')), "{found:?}");
    let nowhere = names(std::path::Path::new("/nonexistent")).unwrap();
    assert!(nowhere.is_empty(), "{nowhere:?}");
}
