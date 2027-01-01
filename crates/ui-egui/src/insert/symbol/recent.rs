//! The symbols used last: the last sixteen characters put into text, newest first, each once, kept with the person's settings.

use crate::app::DiacraftApp;

/// The most symbols kept.
pub(crate) const MOST_RECENT_SYMBOLS: usize = 16;

impl DiacraftApp {
    /// The symbols used last, newest first: those of the person's settings, or the window's own when it has none.
    pub(super) fn symbols_used(&self) -> Vec<char> {
        let kept: &[String] = match self.prefs() {
            Some(profile) => &profile.get().interface.recent_symbols,
            None => &self.ui.insert.recent_symbols,
        };
        kept_characters(kept)
    }

    /// Puts `text` first among the symbols used last, when it is one character that can be kept.
    pub(super) fn note_symbol_used(&mut self, text: &str) {
        let Some(c) = one_character(text) else { return };
        let mut list = vec![c.to_string()];
        list.extend(self.symbols_used().into_iter().map(String::from));
        let list = tidy_symbols(&list);
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.recent_symbols = list);
            }
            None => self.ui.insert.recent_symbols = list,
        }
    }
}

/// `list` as the settings keep it: each entry one character that is no control, each once, at most [`MOST_RECENT_SYMBOLS`], in the order they stand.
pub(crate) fn tidy_symbols(list: &[String]) -> Vec<String> {
    kept_characters(list).into_iter().map(String::from).collect()
}

/// The characters of `list` that are kept.
fn kept_characters(list: &[String]) -> Vec<char> {
    let mut kept = Vec::new();
    for c in list.iter().filter_map(|entry| one_character(entry)) {
        if kept.len() == MOST_RECENT_SYMBOLS {
            break;
        }
        if !kept.contains(&c) {
            kept.push(c);
        }
    }
    kept
}

/// The character `text` is, when it is one that can be kept: one character, and no control.
fn one_character(text: &str) -> Option<char> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if !c.is_control() => Some(c),
        _ => None,
    }
}
