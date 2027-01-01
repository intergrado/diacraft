//! How the words of a topic fill the rows of the pane: words that are wider than their row (in a column of a table a long compound is, and in the narrow pane an address),
//! and what stays with the word before it.
//!
//! egui's row of widgets breaks a text well only after a space. A wider word that follows other words of its row is drawn too far to the left, out of its column, and one
//! at the start of a row breaks at any letter. So a word of prose gets a hyphen where a syllable begins, and code and an address, which a person copies, stay as they are and
//! start a row of their own.

/// The fewest letters that stand before and after a hyphen.
const FEWEST: usize = 3;

/// Consonants that begin a syllable together, in the languages of Help with Latin letters.
const TOGETHER: &[&str] = &[
    "sch", "ch", "ck", "sh", "th", "ph", "qu", "gu", "lh", "nh", "bl", "br", "cl", "cr", "dr", "fl", "fr", "gl", "gr", "kl", "kr", "pl", "pr", "tr",
    "vr",
];

/// A stretch of a text that is drawn by one widget.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Part {
    pub(super) text: String,
    /// The words of the topic, which a screen reader says.
    pub(super) said: String,
    /// It starts a row of its own.
    pub(super) own_row: bool,
}

/// `text` for a row `room` wide, where `width` gives the width of a letter and the last word needs `reserve` more, for what is drawn behind it. It is one part, and more
/// where an address that is wider than the row starts its own.
pub(super) fn parts(text: &str, reserve: f32, room: f32, mut width: impl FnMut(char) -> f32) -> Vec<Part> {
    let mut parts = vec![Part { text: String::new(), said: String::new(), own_row: false }];
    for piece in text.split_inclusive(is_blank) {
        let word = piece.trim_end_matches(is_blank);
        let blank = piece.get(word.len()..).unwrap_or_default();
        let room = if blank.is_empty() { room - reserve } else { room };
        let used = word_width(word, &mut width);
        if used > room && is_address(word) {
            parts.push(Part { text: piece.to_owned(), said: piece.to_owned(), own_row: true });
        } else if let Some(part) = parts.last_mut() {
            part.said.push_str(piece);
            let drawn = if used > room { hyphenated(word, room, &mut width) } else { word.to_owned() };
            // A blank that no longer fits behind a word would begin the next row, so the row ends in its place.
            let last_row = drawn.rsplit('\n').next().unwrap_or_default();
            let fills_the_row = !word.is_empty() && !blank.is_empty() && word_width(last_row, &mut width) + word_width(blank, &mut width) > room;
            part.text.push_str(&drawn);
            part.text.push_str(if fills_the_row { "\n" } else { blank });
        }
    }
    parts.retain(|part| !part.text.is_empty());
    parts
}

/// The start of `text` that stays with the word before it: up to the first blank and with it, so that no row begins with a comma or a blank.
pub(super) fn clinging(text: &str) -> &str {
    let end = text.char_indices().find(|&(_, c)| is_blank(c)).map_or(text.len(), |(at, c)| at.saturating_add(c.len_utf8()));
    text.get(..end).unwrap_or(text)
}

/// The end of `text` that goes with the word after it: its opening marks, with the no-break blank that may follow `(`, `[`, `{` or `«`.
pub(super) fn leading(text: &str) -> &str {
    if let Some((at, c)) = text.char_indices().rev().find(|&(_, c)| is_blank(c)) {
        let suffix = text.get(at.saturating_add(c.len_utf8())..).unwrap_or_default();
        return if only_opening_marks(suffix) { suffix } else { "" };
    }
    let mut start = text.len();
    let mut blank_at = None;
    for (at, c) in text.char_indices().rev() {
        if matches!(c, '\u{a0}' | '\u{202f}') && blank_at.is_none() {
            blank_at = Some(at);
            continue;
        }
        if is_opening_mark(c) {
            if blank_at.take().is_some_and(|_| !takes_no_break_blank(c)) {
                break;
            }
            start = at;
            continue;
        }
        break;
    }
    text.get(start..).unwrap_or_default()
}

/// Whether `c` is an opening mark that stays with the word after it.
fn is_opening_mark(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '«' | '“' | '‘' | '„' | '‚' | '¿' | '¡' | '「' | '『' | '（' | '【' | '《')
}

/// Whether a no-break blank may follow `c` among opening marks.
fn takes_no_break_blank(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '«')
}

/// Whether `suffix` holds only opening marks, with the no-break blanks that may follow `(`, `[`, `{` or `«`.
fn only_opening_marks(suffix: &str) -> bool {
    let mut may_take_blank = false;
    for c in suffix.chars() {
        if matches!(c, '\u{a0}' | '\u{202f}') {
            if !may_take_blank {
                return false;
            }
            may_take_blank = false;
        } else if is_opening_mark(c) {
            may_take_blank = takes_no_break_blank(c);
        } else {
            return false;
        }
    }
    true
}

/// The width of `word`.
pub(super) fn word_width(word: &str, width: impl FnMut(char) -> f32) -> f32 {
    word.chars().map(width).sum()
}

/// Whether a row may end after `c`.
pub(super) fn is_blank(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{202f}')
}

/// `word` with a hyphen and the end of the row wherever a row that is `room` wide ends. A word in a room of less than two letters stays whole.
fn hyphenated(word: &str, room: f32, mut width: impl FnMut(char) -> f32) -> String {
    let letters: Vec<char> = word.chars().collect();
    let hyphen = width('-');
    let mut out = String::with_capacity(word.len() + 4);
    let mut start = 0;
    while let Some(rest) = letters.get(start..).filter(|rest| !rest.is_empty()) {
        let (mut used, mut fits) = (0.0, 0);
        for &letter in rest {
            used += width(letter);
            if used > room {
                break;
            }
            // Room for the hyphen too, unless the letter is one.
            if used + if letter == '-' { 0.0 } else { hyphen } <= room {
                fits += 1;
            }
        }
        if used <= room || fits < 2 {
            out.extend(rest);
            break;
        }
        let end = break_before(rest, fits);
        let kept = rest.get(..end).unwrap_or(rest);
        out.extend(kept);
        out.push_str(if kept.last() == Some(&'-') { "\n" } else { "-\n" });
        start += end;
    }
    out
}

/// How many of the first `most` letters of `word` stand before the break: up to a hyphen of the word, else up to where a syllable begins, else as many as fit.
fn break_before(word: &[char], most: usize) -> usize {
    let after_hyphen = (FEWEST..=most).rev().find(|&at| at.checked_sub(1).and_then(|last| word.get(last)) == Some(&'-'));
    let latest = most.min(word.len().saturating_sub(FEWEST));
    after_hyphen.or_else(|| (FEWEST..=latest).rev().find(|&at| begins_a_syllable(word, at))).unwrap_or(most)
}

/// Whether a syllable begins at the letter `at`: one consonant, or some that belong together, with a vowel after it. Between two equal letters the languages differ, so
/// no syllable is said to begin there.
fn begins_a_syllable(word: &[char], at: usize) -> bool {
    let group = |from: usize, len: usize| {
        let letters: String = word.get(from..from.saturating_add(len)).unwrap_or_default().iter().flat_map(|c| c.to_lowercase()).collect();
        TOGETHER.contains(&letters.as_str())
    };
    let inside_a_group = (1..=2).any(|back| at.checked_sub(back).is_some_and(|from| (back + 1..=3).any(|len| group(from, len))));
    let length = [3, 2].into_iter().find(|&len| group(at, len)).unwrap_or(1);
    let consonant = word.get(at).is_some_and(|c| c.is_alphabetic() && !is_vowel(*c));
    let doubled = at.checked_sub(1).and_then(|before| word.get(before)) == word.get(at);
    let before_a_vowel = word.get(at.saturating_add(length)).is_some_and(|c| is_vowel(*c));
    consonant && !inside_a_group && !doubled && before_a_vowel
}

fn is_vowel(letter: char) -> bool {
    letter.to_lowercase().any(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'à'..='æ' | 'è'..='ï' | 'ò'..='ö' | 'ø'..='ý' | 'œ'))
}

/// Whether `word` is an address or a path, which a hyphen would falsify.
fn is_address(word: &str) -> bool {
    word.contains(['/', '\\', '@', '_'])
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/help/long_words/tests.rs"]
mod tests;
