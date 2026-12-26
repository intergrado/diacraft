//! The form a translated text keeps of its English text: the three dots, the full stop and the blanks.
//!
//! The reader of catalogs holds the `{names}` and the count of plural forms. This holds what it leaves to the translator.

/// The languages that end a sentence with `。` and keep the three dots of a command as three points.
const IDEOGRAPHIC_STOP: [&str; 2] = ["ja", "zh-hans"];

/// The lengths of the runs of blanks in `text`, with a 0 between two letters.
fn runs_of_blanks(text: &str) -> impl Iterator<Item = usize> {
    text.split(|c| c != ' ').map(str::len)
}

/// What `translation` of the language `code` does not keep of `english`, in words; `None` when it keeps it. Both are whole texts, not forms of a count.
pub fn refused(code: &str, english: &str, translation: &str) -> Option<&'static str> {
    if translation != translation.trim() {
        return Some("blanks at the ends of the translation");
    }
    if runs_of_blanks(translation).any(|run| run > 1 && !runs_of_blanks(english).any(|held| held == run)) {
        return Some("two blanks together in the translation, where the English text has no run of as many");
    }
    if translation.ends_with("...") != english.ends_with("...") {
        return Some("the three dots differ from the English text");
    }
    let stop = if IDEOGRAPHIC_STOP.contains(&code) { '。' } else { '.' };
    let ends = |text: &str, stop: char| !text.ends_with("...") && text.ends_with(stop);
    if ends(translation, stop) != ends(english, '.') || (stop != '.' && ends(translation, '.')) {
        return Some("the full stop differs from the English text");
    }
    None
}
