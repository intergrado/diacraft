//! The words of a page's pieces, as completion scripts and manual pages take them: each on one line.

use crate::join::paragraph;
use crate::{Entry, Lookup};

/// The words of the piece that `page` keys `key`, on one line (the line breaks of the page are not part of them), or nothing when no piece has the key. A paragraph has the
/// words of the pieces it goes on into.
pub fn describe(page: &[Entry], key: &str, lookup: Lookup) -> String {
    let Some(at) = page.iter().position(|entry| key_of(entry) == Some(key)) else { return String::new() };
    let words = match page.get(at..) {
        Some(rest @ [Entry::Para { .. }, ..]) => paragraph(rest, lookup).0,
        Some([Entry::Row { key, text, .. } | Entry::Lead { key, text, .. } | Entry::Heading { key, text }, ..]) => lookup(key, text).into_owned(),
        _ => String::new(),
    };
    on_one_line(&words)
}

/// The first sentence of the words of `key` ([`describe`]), without its full stop: the short description a completion script lists beside an option. The whole sentence is the
/// long one, which a manual page gives.
pub fn summary(page: &[Entry], key: &str, lookup: Lookup) -> String {
    let full = describe(page, key, lookup);
    match [full.find(". "), full.find('。')].into_iter().flatten().min() {
        Some(end) => full.get(..end).unwrap_or_default().to_owned(),
        None => full.trim_end_matches(['.', '。']).to_owned(),
    }
}

/// The paragraphs of a command, in the order of the page, each on one line and apart from the options' rows: what a manual page says in its description. A command's pieces are
/// those whose key begins with `command` and a dot.
pub fn paragraphs(page: &[Entry], command: &str, lookup: Lookup) -> Vec<String> {
    let prefix = format!("{command}.");
    let mut said = Vec::new();
    let mut rest = page;
    while let Some(entry) = rest.first() {
        let mut taken = 1;
        if let Entry::Para { key, .. } = *entry
            && key.starts_with(&prefix)
        {
            let (words, pieces) = paragraph(rest, lookup);
            said.push(on_one_line(&words));
            taken = pieces.max(1);
        }
        rest = rest.get(taken..).unwrap_or_default();
    }
    said
}

fn key_of(entry: &Entry) -> Option<&'static str> {
    match *entry {
        Entry::Para { key, .. } | Entry::Row { key, .. } | Entry::Lead { key, .. } | Entry::Heading { key, .. } => Some(key),
        Entry::Blank | Entry::Synopsis { .. } => None,
    }
}

fn on_one_line(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}
