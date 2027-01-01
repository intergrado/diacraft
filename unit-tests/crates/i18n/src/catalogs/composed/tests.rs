//! A text put together of texts that have rows is said in the rows' language, and a text with a part that has none stays as it is.

use std::cell::Cell;

use super::budget::MOST_LOOKUPS;
use super::{Budget, MOST_DEPTH, Parts};

/// The rows the tests know: each English text and its words.
const ROWS: &[(&str, &str)] = &[
    ("the file was read", "die Datei wurde gelesen"),
    ("the file was read.", "die Datei wurde gelesen."),
    ("nothing was kept", "nichts blieb"),
    ("nothing was kept.", "nichts blieb."),
    ("pages", "Seiten"),
    ("3 pages differ", "3 Seiten weichen ab"),
    ("the file is too big", "die Datei ist zu groß"),
    ("this file is not a drawing", "diese Datei ist keine Zeichnung"),
    ("图没有画完", "图没有画完"),
    ("the page was drawn in part", "页面只画了一部分"),
];

fn row(text: &str) -> Option<String> {
    ROWS.iter().find(|(english, _)| *english == text).map(|(_, said)| (*said).to_owned())
}

fn say(text: &str) -> Option<String> {
    Parts { whole: &row, budget: &Budget::new() }.say(text, MOST_DEPTH)
}

#[test]
fn two_sentences_two_notes_and_a_label_are_each_said_in_turn() {
    assert_eq!(say("the file was read. nothing was kept."), Some("die Datei wurde gelesen. nichts blieb.".to_owned()));
    assert_eq!(say("the file was read; nothing was kept"), Some("die Datei wurde gelesen; nichts blieb".to_owned()));
    assert_eq!(say("pages: 3 pages differ"), Some("Seiten: 3 Seiten weichen ab".to_owned()));
}

#[test]
fn the_names_after_a_sentence_and_a_class_word_stay_as_they_are() {
    assert_eq!(say("nothing was kept (a.png, b (copy))."), Some("nichts blieb (a.png, b (copy)).".to_owned()));
    assert_eq!(say("this file is not a drawing (not_zip)"), Some("diese Datei ist keine Zeichnung (not_zip)".to_owned()));
    assert_eq!(say("nothing was kept: Alpha, Beta."), Some("nichts blieb: Alpha, Beta.".to_owned()));
    assert_eq!(say("plan.vsdx: the file is too big"), Some("plan.vsdx: die Datei ist zu groß".to_owned()));
}

#[test]
fn a_full_stop_or_a_capital_that_the_row_lacks_is_put_back() {
    assert_eq!(say("this file is not a drawing."), Some("diese Datei ist keine Zeichnung.".to_owned()));
    assert_eq!(say("The file is too big"), Some("Die Datei ist zu groß".to_owned()));
    assert_eq!(say("the page was drawn in part (a, b)."), Some("页面只画了一部分 (a, b)。".to_owned()));
}

#[test]
fn a_text_with_a_part_that_has_no_row_is_not_said_at_all() {
    assert_eq!(say("the file was read. a part that has no row."), None);
    assert_eq!(say("a part that has no row (a, b)."), None);
    assert_eq!(say("plan: the file is too big"), None, "`plan` is no file's name");
    assert_eq!(say(""), None);
}

#[test]
fn a_hostile_text_takes_no_more_than_the_lookups_allowed() {
    let looked = Cell::new(0usize);
    let none = |_: &str| {
        looked.set(looked.get() + 1);
        None
    };
    let text = "a. ".repeat(1_000);
    assert_eq!(Parts { whole: &none, budget: &Budget::new() }.say(&text, MOST_DEPTH), None);
    assert!(looked.get() <= MOST_LOOKUPS, "{}", looked.get());
}

/// A row whose value is a reason looks the value up again: every lookup of the text takes from one budget, whatever depth it is at.
#[test]
fn a_reason_inside_a_reason_takes_from_the_same_budget_of_lookups() {
    fn nested<'a>(text: &'a str, depth: usize, looked: &'a Cell<usize>, budget: &'a Budget) -> Option<String> {
        let whole = |value: &str| {
            looked.set(looked.get() + 1);
            // The value of a row's place is looked up in turn, as a catalog's hook does.
            depth.checked_sub(1).and_then(|depth| nested(value.get(1..)?, depth, looked, budget))
        };
        Parts { whole: &whole, budget }.say(text, depth)
    }
    let (looked, budget) = (Cell::new(0usize), Budget::new());
    let text = "a. ".repeat(100);
    assert_eq!(nested(&text, MOST_DEPTH, &looked, &budget), None);
    assert!(looked.get() <= MOST_LOOKUPS, "{}", looked.get());
}
