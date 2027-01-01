//! The words of a reason, found at a place of a source.

use super::template::Template;
use crate::code::i18n::source::Token;

/// The most rows a text makes with the nouns of its places.
const MOST_ROWS: usize = 100;

/// The words of a reason, found at a place of a source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Words {
    /// The file, from the root.
    pub(super) path: String,
    /// The line of its first literal.
    pub(super) line: usize,
    /// What it says: one text, or the text for one and the text for other numbers.
    pub(super) forms: Vec<Template>,
    /// The words of the `// i18n:` comments above it that name no nouns.
    pub(super) notes: Vec<String>,
    /// The nouns that a comment says a place holds, by the place's name.
    pub(super) nouns: Vec<(String, Vec<String>)>,
    /// Whether the code chooses some of its words by a count of one.
    pub(super) counts_by_hand: bool,
}

impl Words {
    /// The words with the comments `above` them, each a note or the nouns of a place: `what = page | layer | shape`.
    pub(super) fn new(path: &str, line: usize, forms: Vec<Template>, above: &[String]) -> Words {
        let is_place = |name: &str| forms.iter().any(|form| form.places().any(|place| place.name == name));
        let (nouns, notes): (Vec<_>, Vec<_>) =
            above.iter().map(|note| (nouns_of(note).filter(|(name, _)| is_place(name)), note)).partition(|(nouns, _)| nouns.is_some());
        Words {
            path: path.to_owned(),
            line,
            notes: notes.into_iter().map(|(_, note)| note.clone()).collect(),
            nouns: nouns.into_iter().filter_map(|(nouns, _)| nouns).collect(),
            forms,
            counts_by_hand: false,
        }
    }

    /// The English text as it was found, its places named.
    pub(super) fn english(&self) -> String {
        written(&self.forms, Template::english)
    }

    /// The text with its places unnamed.
    pub(super) fn unnamed(&self) -> String {
        written(&self.forms, Template::unnamed)
    }

    /// The forms of each row: one row, or one for each noun of each place that has nouns. `Err` is the number of rows, when it is more than a text may make.
    pub(super) fn rows(&self) -> Result<Vec<Vec<Template>>, usize> {
        let count = self.nouns.iter().fold(1usize, |count, (_, nouns)| count.saturating_mul(nouns.len()));
        if count > MOST_ROWS {
            return Err(count);
        }
        let mut rows = vec![self.forms.clone()];
        for (name, nouns) in &self.nouns {
            let with = |row: &Vec<Template>, noun: &String| -> Vec<Template> { row.iter().map(|form| form.with(name, noun)).collect() };
            rows = rows.iter().flat_map(|row| nouns.iter().map(move |noun| with(row, noun))).collect();
        }
        Ok(rows)
    }
}

/// The forms of a row as its English text: a count's two are joined by `|`.
pub(super) fn written(forms: &[Template], form: impl Fn(&Template) -> String) -> String {
    forms.iter().map(form).collect::<Vec<_>>().join("|")
}

/// Whether `text` says something: a letter, and a blank between its words. A word alone is an id or a noun that a sentence takes in.
pub(super) fn says_something(text: &str) -> bool {
    text.chars().any(char::is_alphabetic) && text.trim().contains(char::is_whitespace)
}

/// The text of `token` and its line, when it is a literal.
pub(super) fn literal(token: Option<&Token>) -> Option<(&str, usize)> {
    match token {
        Some(Token::Text { text, line }) => Some((text.as_str(), *line)),
        _ => None,
    }
}

/// The name and the nouns of a comment that says what a place holds.
fn nouns_of(note: &str) -> Option<(String, Vec<String>)> {
    let (name, nouns) = note.split_once(" = ")?;
    let nouns: Vec<String> = nouns.split('|').map(|noun| noun.trim().to_owned()).filter(|noun| !noun.is_empty()).collect();
    (!nouns.is_empty()).then(|| (name.trim().to_owned(), nouns))
}
