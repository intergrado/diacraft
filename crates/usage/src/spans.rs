//! The paint of the words: which stretches of running words, a usage line or a label are names and which are places to fill in.

use crate::wide::is_wide;

/// What a stretch of the page is, for its paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Plain,
    Heading,
    /// A name a person types: a command, an option, a value, a variable.
    Literal,
    /// A place a person fills in: `FILE`, `ADDR`, `<command>`.
    Placeholder,
}

/// The stretches of a text, each with its role.
pub(crate) type Spans<'a> = Vec<(Role, &'a str)>;

/// The paint of running words: a name in backticks, and an option (`--out`, `-h`) wherever it stands.
pub(crate) fn prose(text: &str) -> Spans<'_> {
    let mut spans = Vec::new();
    let mut plain_from = 0;
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let before = text[..at].chars().next_back();
        let styled = if let Some(tail) = rest.strip_prefix('`') {
            tail.find('`').map(|end| end + 2)
        } else if rest.starts_with('-') && before.is_none_or(|c| !(in_a_name(c) || matches!(c, '-' | '_' | '.' | '/' | ':'))) {
            option_len(rest)
        } else {
            None
        };
        match styled {
            Some(len) => {
                if plain_from < at {
                    spans.push((Role::Plain, &text[plain_from..at]));
                }
                spans.push((Role::Literal, &text[at..at + len]));
                at += len;
                plain_from = at;
            }
            None => at += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    if plain_from < text.len() {
        spans.push((Role::Plain, &text[plain_from..]));
    }
    spans
}

/// The paint of a usage line or an option's label: the first `program_words` words are names (`diacraft-cli mcp`; all of them with `usize::MAX`), an option is a name, an
/// upper case word or one in angle brackets is a place to fill in, and any other word is a name too (a value typed as it stands: `outlines`). Brackets, bars and dots are plain.
pub(crate) fn usage_spans(text: &str, program_words: usize) -> Spans<'_> {
    let is_break = |c: char| c.is_whitespace() || matches!(c, '[' | ']' | '|' | '(' | ')');
    let mut spans = Vec::new();
    let mut word_no = 0usize;
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let plain = rest.find(|c: char| !is_break(c)).unwrap_or(rest.len());
        if plain > 0 {
            spans.push((Role::Plain, &rest[..plain]));
            at += plain;
            continue;
        }
        let end = rest.find(is_break).unwrap_or(rest.len());
        let word = &rest[..end];
        // The commas and dots that end a word (`-V,`, `FILE...`) are not a part of it.
        let core = word.trim_end_matches([',', '.']);
        if core.is_empty() {
            spans.push((Role::Plain, word));
        } else {
            spans.push((role_of_word(core, word_no < program_words), core));
            if core.len() < word.len() {
                spans.push((Role::Plain, &word[core.len()..]));
            }
        }
        word_no += 1;
        at += end;
    }
    spans
}

/// The length of the option that `text` begins with: `--name` (a letter, then letters, digits and hyphens) or `-x` (one letter, then nothing a name continues with).
fn option_len(text: &str) -> Option<usize> {
    if let Some(name) = text.strip_prefix("--") {
        let len = name.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(name.len());
        let name = name.get(..len).unwrap_or_default().trim_end_matches('-');
        return name.starts_with(|c: char| c.is_ascii_alphabetic()).then_some(2 + name.len());
    }
    let letter = text.strip_prefix('-')?;
    let mut chars = letter.chars();
    let first = chars.next().filter(char::is_ascii_alphabetic)?;
    chars.next().is_none_or(|c| !(in_a_name(c) || c == '-')).then_some(1 + first.len_utf8())
}

/// A letter or digit that a name goes on with. A wide one does not: Japanese and Chinese set an option against a word with no blank between.
fn in_a_name(c: char) -> bool {
    c.is_alphanumeric() && !is_wide(c)
}

fn role_of_word(word: &str, program: bool) -> Role {
    if word.is_empty() || word.chars().all(|c| matches!(c, '.' | '-')) {
        return Role::Plain;
    }
    let shouting =
        word.chars().any(|c| c.is_ascii_uppercase()) && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, ',' | '_'));
    if program {
        Role::Literal
    } else if (word.starts_with('<') && word.ends_with('>')) || shouting || word == "options" {
        Role::Placeholder
    } else {
        Role::Literal
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/usage/src/spans/tests.rs"]
mod tests;
