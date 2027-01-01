//! What the names in a setting stand for, by the declarations round them. The tests find it themselves, so that no fault of a reader is in it.

use diacraft_bpmn::model::Settings;
use diacraft_container::xml::{El, Node};

pub(super) const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// A prefix and what it stands for. An empty prefix is the default namespace. In a list the innermost is the last.
pub(super) type Bound = (String, String);

/// What `prefix` stands for in `scope`.
pub(super) fn uri_of<'s>(scope: &'s [Bound], prefix: &str) -> Option<&'s str> {
    scope.iter().rev().find(|(one, _)| one == prefix).map(|(_, uri)| uri.as_str())
}

/// The prefix that the attribute `name` declares.
pub(super) fn declares(name: &str) -> Option<&str> {
    if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") }
}

/// The attribute that declares `prefix`.
pub(super) fn declaration(prefix: &str) -> String {
    if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") }
}

/// Everything in `scope` as declarations, each prefix once.
pub(super) fn flat(scope: &[Bound]) -> Vec<(String, String)> {
    let mut prefixes: Vec<&str> = scope.iter().map(|(prefix, _)| prefix.as_str()).collect();
    prefixes.sort_unstable();
    prefixes.dedup();
    prefixes.into_iter().filter_map(|prefix| Some((declaration(prefix), uri_of(scope, prefix)?.to_owned()))).collect()
}

/// The words that stand directly before a colon in `text`.
pub(super) fn words(text: &str) -> Vec<&str> {
    let mut pieces: Vec<&str> = text.split(':').collect();
    pieces.pop();
    let name = |piece: &str| {
        let before = piece.trim_end_matches(|c: char| c.is_alphanumeric() || "_-.".contains(c)).len();
        before + piece[before..].find(|c: char| c.is_alphabetic() || c == '_').unwrap_or(piece.len() - before)
    };
    pieces.into_iter().map(|piece| &piece[name(piece)..]).filter(|word| !word.is_empty()).collect()
}

/// Each word before a colon in the values and the texts of the elements of `settings`, and each type without a prefix, with the namespace it stands for. `None` for a word that is no prefix.
///
/// The value of an attribute that stands on an element of the standard is not among them: its prefix may mean something else in another file.
pub(super) fn meanings(settings: &Settings) -> Vec<(String, Option<String>)> {
    let mut found = Vec::new();
    for node in settings.parts.iter().flat_map(|part| &part.content) {
        if let Node::El(el) = node {
            element(el, &mut Vec::new(), &mut found);
        }
    }
    found
}

fn element(el: &El, scope: &mut Vec<Bound>, found: &mut Vec<(String, Option<String>)>) {
    let before = scope.len();
    scope.extend(el.attrs.iter().filter_map(|(name, uri)| Some((declares(name)?.to_owned(), uri.clone()))));
    // The attributes of an element are in no order, and their names may have other prefixes.
    let mut said: Vec<(&str, &str, &str)> = Vec::new();
    for (name, value) in el.attrs.iter().filter(|(name, _)| declares(name).is_none()) {
        let (prefix, local) = name.split_once(':').unwrap_or(("", name));
        said.push((if prefix.is_empty() { "" } else { uri_of(scope, prefix).unwrap_or(prefix) }, local, value));
    }
    said.sort_unstable();
    for (space, local, value) in said {
        found.extend(named(value, scope));
        if (space, local) == (INSTANCE, "type") && !value.contains(':') {
            found.push((String::new(), uri_of(scope, "").filter(|uri| !uri.is_empty()).map(str::to_owned)));
        }
    }
    // Texts side by side are one, so a word may begin in one and end in the next.
    let mut text = String::new();
    for node in &el.children {
        if let Node::Text(more) | Node::CData(more) = node {
            text.push_str(more);
            continue;
        }
        found.extend(named(&std::mem::take(&mut text), scope));
        if let Node::El(child) = node {
            element(child, scope, found);
        }
    }
    found.extend(named(&text, scope));
    scope.truncate(before);
}

fn named(text: &str, scope: &[Bound]) -> Vec<(String, Option<String>)> {
    words(text).into_iter().map(|word| (word.to_owned(), uri_of(scope, word).map(str::to_owned))).collect()
}
