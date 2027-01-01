//! The languages a person can pick, the person's own first (`language.list`).
//!
//! **What is listed.** Every tag the table lists ([`diacraft_doc::lang::known`]), the person's editing languages and the languages the open drawing holds, each once, by its English name.
//! The editing languages stand first, in the order the person keeps them, so the preferred one is the first entry. A filter keeps the entries whose name or tag holds each of its words, in
//! any order and case ([`keeps_language`]).

use diacraft_doc::lang::{self, Tag};
use diacraft_sort::SharedSort as _;

/// One entry of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ListedLanguage {
    pub tag: Tag,
    /// The tag's English name (`English (United Kingdom)`), or the tag itself for no name.
    pub name: String,
    /// Whether it is one of the person's editing languages.
    pub editing: bool,
    /// Whether the open drawing holds it.
    pub in_document: bool,
}

/// What a list is asked for.
pub(crate) struct Ask<'a> {
    /// The person's editing languages, the preferred one first.
    pub editing: &'a [Tag],
    /// The languages the open drawing holds, sorted.
    pub document: &'a [Tag],
    /// Words each of which the tag or the name must hold, in any order and case; none keeps every entry.
    pub filter: Option<&'a str>,
    /// Only the languages the open drawing holds.
    pub only_document: bool,
}

/// The list `ask` names: the person's editing languages in their order, then the rest by English name.
pub(crate) fn list_languages(ask: &Ask<'_>) -> Vec<ListedLanguage> {
    let mut tags: Vec<Tag> = lang::known().iter().filter_map(|text| lang::parse(text).ok()).collect();
    for tag in ask.editing.iter().chain(ask.document) {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    let words = ask.filter.map(filter_words).unwrap_or_default();
    let mut entries: Vec<(Option<usize>, ListedLanguage)> = tags
        .into_iter()
        .map(|tag| {
            let rank = ask.editing.iter().position(|own| *own == tag);
            let in_document = ask.document.contains(&tag);
            (rank, ListedLanguage { name: lang::english_name(&tag), editing: rank.is_some(), in_document, tag })
        })
        .filter(|(_, entry)| !ask.only_document || entry.in_document)
        .filter(|(_, entry)| keeps_language(&words, &entry.name, entry.tag.as_str()))
        .collect();
    entries.shared_sort_by(|a, b| match (a.0, b.0) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.1.name.cmp(&b.1.name).then_with(|| a.1.tag.cmp(&b.1.tag)),
    });
    entries.into_iter().map(|(_, entry)| entry).collect()
}

/// The words of a filter of a list of languages, in lower case, each once.
pub fn filter_words(filter: &str) -> Vec<String> {
    let mut words: Vec<String> = filter.split_whitespace().map(str::to_lowercase).collect();
    words.shared_sort();
    words.dedup();
    words
}

/// Whether the entry of `name` and `tag` is kept by `words` ([`filter_words`]): each word is in the name or in the tag, in any case. No words keep every entry.
pub fn keeps_language(words: &[String], name: &str, tag: &str) -> bool {
    if words.is_empty() {
        return true;
    }
    let (name, tag) = (name.to_lowercase(), tag.to_lowercase());
    words.iter().all(|word| name.contains(word.as_str()) || tag.contains(word.as_str()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/language/list/tests.rs"]
mod tests;
