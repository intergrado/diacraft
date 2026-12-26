//! The search of File > New: the templates of the built-in catalogue that have a word starting with each word of a query.
//!
//! The query and a template's name, category, ID, description and keywords are folded and cut into words by the help's own matcher
//! ([`diacraft_help::fold`]), so case, accents and the width of a letter do not count, and a word is a run of letters and digits. A query of
//! no words keeps every template. Nothing outside the catalogue is read but the words of the window's language, where one is asked for: a template is found by its English words and by
//! those the window shows.

use diacraft_help::fold::{Casing, fold, starts_word, words};
use diacraft_i18n::Lang;

use super::words::{category, listed};
use super::{TemplateSpec, templates};

/// The longest query, in characters. A longer one is refused and not cut: a word cut off would find more templates, not fewer.
pub const MAX_SEARCH_CHARS: usize = 128;

/// The templates of the built-in catalogue that `query` finds, in the catalogue's order; `None` for a query of more than [`MAX_SEARCH_CHARS`] characters.
pub fn search(query: &str) -> Option<Vec<&'static TemplateSpec>> {
    search_in(query, Lang::EN)
}

/// [`search`] that also finds a template by the name, the category and the text `lang` shows for it.
pub fn search_in(query: &str, lang: Lang) -> Option<Vec<&'static TemplateSpec>> {
    if query.chars().nth(MAX_SEARCH_CHARS).is_some() {
        return None;
    }
    let folded = fold(query, Casing::Standard);
    let wanted: Vec<&str> = words(&folded).collect();
    Some(templates().iter().filter(|t| wanted.is_empty() || finds(t, &wanted, lang)).collect())
}

/// Whether each of the folded words `wanted` starts a word of the template's name, category, ID, description or keywords, or of what `lang` shows for the first, second and fourth.
fn finds(t: &TemplateSpec, wanted: &[&str], lang: Lang) -> bool {
    let shown = [listed(lang, t.id, t.name), category(lang, t.category), listed(lang, t.id, t.description)];
    let text = fold(&[&[t.name, t.category, t.id, t.description, t.keywords()][..], &shown[..]].concat().join(" "), Casing::Standard);
    wanted.iter().all(|w| words(&text).any(|word| starts_word(word, w)))
}
