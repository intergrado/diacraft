//! Curly quotation marks for straight ones, with the rules of feet and inches, contractions, abbreviated years and the thousands separator.

use super::Quotes;
use super::characters::{is_dash, is_letter, is_word_char};
use super::draft::Draft;
use super::language::Language;

const APOSTROPHE: char = '’';

/// What may stand between two digits of one number: `6.5`, `1,200`, `1/2` and `2x4`.
const WITHIN_NUMBER: [char; 5] = ['.', ',', '/', 'x', 'X'];

/// Puts the mark just typed, or a mark the character just typed shows to be another one, right.
pub(super) fn correct(draft: &mut Draft, after: &str, marks: &Quotes, language: &Language) {
    match draft.typed() {
        '"' => curl(draft, true, after, marks),
        '\'' => curl(draft, false, after, marks),
        c if is_letter(c) => mend_contraction(draft, marks),
        _ => {}
    }
    mend_year(draft, marks);
    if language.parts_thousands_with_a_mark() {
        mend_thousands(draft, marks);
    }
}

/// Puts the closing mark of a quotation that is open in the place of the straight one just typed, and does nothing else: the opening mark was curled before a letter showed
/// that only the replacement list acts on the text.
pub(super) fn close(draft: &mut Draft, marks: &Quotes) {
    let outer = draft.typed() == '"';
    let (open, close) = marks.pair(outer);
    if (outer || draft.typed() == '\'') && !opens(draft, outer, marks) && is_open(draft.before(), open, close) {
        draft.replace(draft.end()..draft.end().saturating_add(1), &marks.closing(outer));
    }
}

/// The curly mark for the straight one just typed. It stays straight after a number that no quotation holds, where it means feet or inches.
fn curl(draft: &mut Draft, outer: bool, after: &str, marks: &Quotes) {
    let mark = if opens(draft, outer, marks) {
        if !outer && begins_with_year(after) { APOSTROPHE.to_string() } else { marks.opening(outer) }
    } else {
        let (open, close) = marks.pair(outer);
        let quoted = is_open(draft.before(), open, close);
        if !quoted && ends_with_number(draft.before()) {
            return;
        }
        let apostrophe = !outer && (!quoted || after.starts_with(is_letter));
        if apostrophe { APOSTROPHE.to_string() } else { marks.closing(outer) }
    };
    draft.replace(draft.end()..draft.end().saturating_add(1), &mark);
}

/// Whether the mark just typed opens a quotation: at the start of the paragraph, and after white space, an opening bracket, a hyphen, a dash or the opening mark of the
/// other pair.
fn opens(draft: &Draft, outer: bool, marks: &Quotes) -> bool {
    let mut at = draft.end();
    // The space that belongs to an opening mark is part of it.
    if marks.after_open.is_some()
        && draft.character_before(at) == marks.after_open
        && draft.character_before(at.saturating_sub(1)) == Some(marks.open)
    {
        at = at.saturating_sub(1);
    }
    let Some(last) = draft.character_before(at) else { return draft.opens_paragraph() };
    let (open, close) = marks.pair(!outer);
    last.is_whitespace() || is_dash(last) || matches!(last, '(' | '[' | '{') || (last == open && open != close)
}

/// Whether a quotation of the pair is open at the end of `text`. An apostrophe inside a word closes none, and where one mark both opens and closes, each closes the last.
fn is_open(text: &[char], open: char, close: char) -> bool {
    let is_word = |at: Option<usize>| at.and_then(|at| text.get(at)).is_some_and(|c| is_word_char(*c));
    let mut quoted = false;
    for (at, c) in text.iter().enumerate() {
        if *c == close && is_word(at.checked_sub(1)) && is_word(at.checked_add(1)) {
            continue;
        }
        if *c == open && (open != close || !quoted) {
            quoted = true;
        } else if *c == close {
            quoted = false;
        }
    }
    quoted
}

/// Whether `text` ends with a number: digits with what may stand between them, and no letter before them, as in `Q4`.
fn ends_with_number(text: &[char]) -> bool {
    let is_digit = |at: Option<usize>| at.and_then(|at| text.get(at)).is_some_and(|c| c.is_numeric());
    let in_number = |at: usize| {
        is_digit(Some(at)) || (text.get(at).is_some_and(|c| WITHIN_NUMBER.contains(c)) && is_digit(at.checked_sub(1)) && is_digit(at.checked_add(1)))
    };
    let Some(start) = (0..text.len()).rev().take_while(|at| in_number(*at)).last() else { return false };
    start.checked_sub(1).and_then(|at| text.get(at)).is_none_or(|c| !is_word_char(*c))
}

/// A closing mark that a letter follows straight after a word or a number is an apostrophe: `‚Geht‘s` becomes `‚Geht’s`.
fn mend_contraction(draft: &mut Draft, marks: &Quotes) {
    let [.., word, mark] = draft.before() else { return };
    if *mark == marks.close_inner && *mark != APOSTROPHE && is_word_char(*word) {
        put_before_end(draft, 1, APOSTROPHE);
    }
}

/// An opening mark that stands for the century is an apostrophe: `‘99 ` becomes `’99 `.
fn mend_year(draft: &mut Draft, marks: &Quotes) {
    let [.., mark, tens, ones] = draft.before() else { return };
    let year = *mark == marks.open_inner && *mark != APOSTROPHE && tens.is_ascii_digit() && ones.is_ascii_digit();
    if year && ends_figure(draft.typed()) {
        put_before_end(draft, 3, APOSTROPHE);
    }
}

/// A closing mark between a whole number and three digits is the thousands separator, which is straight: `‘1’000 ` becomes `‘1'000 `.
fn mend_thousands(draft: &mut Draft, marks: &Quotes) {
    let [.., whole, mark, hundreds, tens, ones] = draft.before() else { return };
    let grouped = [whole, hundreds, tens, ones].iter().all(|c| c.is_ascii_digit()) && (*mark == marks.close_inner || *mark == APOSTROPHE);
    let closed = matches!(draft.typed_text(), [c] if *c == marks.close_inner || *c == APOSTROPHE);
    if grouped && (closed || ends_figure(draft.typed())) {
        put_before_end(draft, 4, '\'');
    }
}

/// Puts `mark` in the place of the character `back` characters before the one just typed.
fn put_before_end(draft: &mut Draft, back: usize, mark: char) {
    if let Some(at) = draft.end().checked_sub(back) {
        draft.replace(at..at.saturating_add(1), &mark.to_string());
    }
}

/// Whether `text` begins with two digits and what ends a figure.
fn begins_with_year(text: &str) -> bool {
    let mut next = text.chars();
    let digits = next.by_ref().take(2).filter(char::is_ascii_digit).count();
    digits == 2 && next.next().is_some_and(ends_figure)
}

/// Whether `c` ends a figure for the rules of years and thousands: white space or one of `. , ! ? ; : - )`.
fn ends_figure(c: char) -> bool {
    c.is_whitespace() || matches!(c, '.' | ',' | '!' | '?' | ';' | ':' | '-' | ')')
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/smart_quotes/tests.rs"]
mod tests;
