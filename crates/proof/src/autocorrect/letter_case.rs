//! The capital and the small form of a letter, in the way of a language.

use super::language::Language;

/// The capital that a word begins with for the small letter `c`: `İ` for `i` in Turkish. `None` for a letter with no single capital, and for one whose capital begins no
/// word: Georgian.
pub(super) fn capital(c: char, language: &Language) -> Option<char> {
    if c == 'i' && language.is_turkic() {
        return Some('İ');
    }
    let mut mapped = c.to_uppercase();
    let single = mapped.next().filter(|_| mapped.next().is_none());
    single.filter(|up| *up != c && !matches!(c, '\u{10d0}'..='\u{10ff}'))
}

/// The small form of `c`, and `c` where it has none: `ı` for `I` in Turkish. `İ` is the single letter `i`, with no dot left over.
pub(super) fn small(c: char, language: &Language) -> char {
    match c {
        'I' if language.is_turkic() => 'ı',
        'İ' => 'i',
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}
