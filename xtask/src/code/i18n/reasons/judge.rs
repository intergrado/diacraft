//! What a catalog could not hold or a translator could not do of the words of a reason.

use diacraft_i18n::{FEWEST_LETTERS, is_checked_place};

use super::ENGLISH_FOLDER;
use super::template::{Piece, Template};
use super::words::{Words, written};

/// The most places of a row. The matcher tries the ways to part a text among them, so their number bounds its work.
const MOST_PLACES: usize = 5;

/// The places whose value is a noun that the code chooses.
const NOUNS: &[&str] = &["what", "kind"];

/// What is wrong with `words`, in words, each once. Nothing is wrong with a text that makes its rows.
pub(super) fn faults(words: &Words) -> Vec<String> {
    let rows = match words.rows() {
        Ok(rows) => rows,
        Err(count) => return vec![format!("the nouns of its places make {count} rows, too many to translate: say it in fewer words of the code")],
    };
    let mut found = Vec::new();
    if words.counts_by_hand {
        found.push("its words are chosen by a count: write two whole sentences in `counted!(n, …, …)`".to_owned());
    }
    for row in &rows {
        for fault in row.iter().flat_map(form_faults).chain(count_faults(row)) {
            if !found.contains(&fault) {
                found.push(fault);
            }
        }
    }
    found
}

/// What is wrong with one text.
fn form_faults(form: &Template) -> Vec<String> {
    let mut found = Vec::new();
    let places = form.places().count();
    let letters = form.words().flat_map(str::chars).filter(|c| c.is_alphabetic()).count();
    let english = form.english();
    if form.has_touching_places() {
        found.push("two places stand side by side, so where the first value ends is not known: put words between them".to_owned());
    }
    if places > MOST_PLACES {
        found.push(format!("it has {places} places, and a row has at most {MOST_PLACES}"));
    }
    let has_unchecked = form
        .pieces
        .iter()
        .enumerate()
        .any(|(at, piece)| matches!(piece, Piece::Place(place) if !is_checked_place(&place.name) && !form.is_quoted(at)));
    // With few letters of its own a text fits others, unless the window checks each value: a number, a cell's name, a reason with a row, or a name in quotes.
    if places > 0 && letters < FEWEST_LETTERS && has_unchecked {
        found.push(format!(
            "it has {letters} letters of its own, fewer than {FEWEST_LETTERS}, and would fit other texts: say more, or list it in {ENGLISH_FOLDER}/ when only programs meet it"
        ));
    }
    if english != english.trim() {
        found.push("it begins or ends with a blank, so it is a part of a sentence: write the whole one".to_owned());
    }
    let is_noun = |name: &str| NOUNS.contains(&name.trim_end_matches(|c: char| c.is_ascii_digit()));
    for (at, piece) in form.pieces.iter().enumerate() {
        if let Piece::Place(place) = piece
            && is_noun(&place.name)
            && !form.is_quoted(at)
        {
            let name = &place.name;
            found.push(format!("`{{{name}}}` is a noun the code chooses: name each one above the text, `// i18n: {name} = page | layer | shape`"));
        }
    }
    found
}

/// What is wrong with the two texts of a count, as a row.
fn count_faults(row: &[Template]) -> Vec<String> {
    let [one, other] = row else { return Vec::new() };
    let mut found = Vec::new();
    if written(row, Template::english).matches('|').count() != 1 {
        found.push("a form of the count holds a `|`, which parts the two forms in its row".to_owned());
    }
    let names = |form: &Template| {
        let mut names: Vec<String> = form.places().map(|place| place.name.clone()).collect();
        names.sort_unstable();
        names
    };
    if names(one) != names(other) {
        found.push("the two texts of the count have other places: both hold `{n}` and the same others".to_owned());
    }
    if !names(one).iter().any(|name| name == "n") {
        found.push("the texts of the count have no place `{n}`".to_owned());
    }
    found
}
