//! What a search says about itself (`outcome.rs`): how many matched and are listed, and which stencils got no place at all.

use std::sync::Arc;

use diacraft_doc::Document;

use super::super::{Query, answer, search};
use crate::stencil::opened::{ModelCost, OpenedStencil, OpenedStencils};

/// A word no stencil DiaCraft ships is found by.
const WORD: &str = "qzxgizmo";

/// Stencil files of the names and master counts `held`, each master named by [`WORD`] and its number.
fn stencils(held: &[(&str, u32)]) -> OpenedStencils {
    let mut opened = OpenedStencils::new();
    for (name, masters) in held {
        let mut doc = Document::new_blank();
        for i in 1..=*masters {
            let name = Some(Arc::from(format!("{WORD} {i}")));
            doc.masters.push(Arc::new(diacraft_doc::Master { id: i, name, ..diacraft_doc::Master::default() }));
        }
        let id = opened.next_id();
        opened.try_add(OpenedStencil::new(id, (*name).to_owned(), None, 0, ModelCost::default(), doc), None).unwrap();
    }
    opened
}

/// The notes of a search for [`WORD`] in `held`, and its answer's `stencils_left_out`.
fn said(held: &[(&str, u32)]) -> (Vec<String>, serde_json::Value) {
    let query = Query::parse(WORD, true).unwrap();
    let outcome = search(&stencils(held), &query);
    let answer = answer(WORD, &query, &outcome);
    (outcome.notes(), answer["stencils_left_out"].clone())
}

#[test]
fn the_note_names_the_stencil_that_got_no_place() {
    let (notes, left) = said(&[("Alpha", 500), ("Bravo", 1)]);
    assert_eq!(
        notes,
        ["501 masters match and 500 are listed: give more words to narrow the search. 1 stencil with matches is not listed: Bravo."],
        "a full list leaves the next stencil out, and the note says which"
    );
    assert_eq!(left, 1);
}

#[test]
fn the_note_names_three_stencils_in_the_order_of_the_headings() {
    // Opened in the opposite order: the names are the headings' order.
    let (notes, left) = said(&[("Delta", 1), ("Charlie", 1), ("Bravo", 1), ("Alpha", 500)]);
    assert_eq!(
        notes,
        [
            "503 masters match and 500 are listed: give more words to narrow the search. 3 stencils with matches are not listed: Bravo, Charlie, Delta."
        ]
    );
    assert_eq!(left, 3);
}

#[test]
fn past_three_names_the_note_counts_the_rest() {
    let (notes, left) = said(&[("Alpha", 500), ("Bravo", 1), ("Charlie", 1), ("Delta", 1), ("Echo", 1), ("Foxtrot", 1)]);
    assert_eq!(
        notes,
        [
            "505 masters match and 500 are listed: give more words to narrow the search. 5 stencils with matches are not listed: Bravo, Charlie, Delta \
             and 2 more."
        ]
    );
    assert_eq!(left, 5);
}

#[test]
fn a_list_that_holds_every_match_says_nothing() {
    let (notes, left) = said(&[("Alpha", 499), ("Bravo", 1)]);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(left, 0);
}

#[test]
fn a_cut_list_with_every_stencil_on_it_names_none() {
    let (notes, left) = said(&[("Alpha", 600)]);
    assert_eq!(notes, ["600 masters match and 500 are listed: give more words to narrow the search"]);
    assert_eq!(left, 0);
}

/// A stencil file's name is the file's to choose: each name in the note is cut, so the note stays short enough for the window to show whole.
#[test]
fn a_long_name_is_cut_in_the_note() {
    let long = |c: &str| c.repeat(2_000);
    let names = [long("b"), long("c"), long("d")];
    let mut held = vec![("Alpha", 500)];
    held.extend(names.iter().map(|n| (n.as_str(), 1)));
    let (notes, _) = said(&held);
    let note = notes.first().expect("a note");
    assert!(note.chars().count() <= 400, "{} characters", note.chars().count());
    assert!(note.contains(&format!("{}…", "b".repeat(64))), "{note}");
}

/// The words of a cut list with stencils that got no place, for 1, 2 and 1,000 of them with one named, and for two named out of two.
#[test]
fn the_words_of_the_stencils_left_out_are_the_words_of_the_count() {
    let left = |matched: usize, names: &[&str]| {
        let outcome = crate::stencil::catalogue::search::Outcome {
            groups: Vec::new(),
            matches: 5,
            near: false,
            listed: 4,
            stencils_matched: matched,
            left_out: names.iter().map(|name| (*name).to_owned()).collect(),
            searched: 0,
            total: 0,
            stopped: None,
            lacks_rows: false,
            tokens: 0,
            bytes: 0,
            keywords_cut: 0,
        };
        outcome.notes().join("\n")
    };
    let cut = "5 masters match and 4 are listed: give more words to narrow the search";
    assert_eq!(left(0, &[]), cut);
    assert_eq!(left(1, &["A"]), format!("{cut}. 1 stencil with matches is not listed: A."));
    assert_eq!(left(2, &["A", "B"]), format!("{cut}. 2 stencils with matches are not listed: A, B."));
    assert_eq!(left(2, &["A"]), format!("{cut}. 2 stencils with matches are not listed: A and 1 more."));
    assert_eq!(left(1000, &["A"]), format!("{cut}. 1000 stencils with matches are not listed: A and 999 more."));
}
