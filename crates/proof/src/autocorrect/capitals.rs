//! The capitals of the word before the caret: Caps Lock, two initial capitals, the names of days and the first letter of a sentence.

use super::characters::{is_east_asian_or_right_to_left, is_letter, is_line_break, is_quote};
use super::draft::Draft;
use super::format_as_typed::is_symbol;
use super::language::Language;
use super::letter_case::{capital, small};
use super::{Exceptions, Rules};

/// The names of days in English, whose capital the other languages of DiaCraft's lists do not ask for.
const DAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

/// The first words of a web or mail address, which keep their small letters.
const ADDRESSES: [&str; 5] = ["ftp", "http", "https", "mailto", "www"];

/// Puts the capitals of the word that the character just typed ends right. `replaced` is where a replacement starts that ends there: its first word may begin a sentence,
/// and its capitals are those of the list.
pub(super) fn correct(draft: &mut Draft, replaced: Option<usize>, rules: &Rules, exceptions: &Exceptions, language: &Language) {
    let typed = draft.typed();
    if is_letter(typed) || is_symbol(typed) || !language.has_capitals() {
        return;
    }
    let start = draft.word_start();
    let word = draft.before().get(start..).unwrap_or_default().to_vec();
    if word.iter().any(|c| is_east_asian_or_right_to_left(*c)) {
        return;
    }
    let begins = !word.is_empty() && draft.begins_word(start);
    if begins
        && replaced.is_none()
        && let Some(mended) = with_right_capitals(&word, rules, exceptions, language)
    {
        draft.replace(start..draft.end(), &mended);
    }
    if begins && rules.day_names && language.is_english() && DAYS.contains(&word.iter().collect::<String>().as_str()) {
        capitalize(draft, start, language);
    }
    let start = replaced.unwrap_or(start);
    if rules.sentence_capitals && starts_sentence(draft, start, exceptions) && may_take_capital(draft, start) {
        capitalize(draft, start, language);
    }
}

/// The word typed under Caps Lock (`hELLO`) or with two initial capitals (`TWo`) as it was meant. `None` for a word of fewer than three letters, one of the exceptions and
/// one that is right.
fn with_right_capitals(word: &[char], rules: &Rules, exceptions: &Exceptions, language: &Language) -> Option<String> {
    let [first, second, rest @ ..] = word else { return None };
    if rest.is_empty() || !second.is_uppercase() || exceptions.keeps_capitals(&word.iter().collect::<String>()) {
        return None;
    }
    let any_small = rest.iter().any(|c| c.is_lowercase());
    let any_capital = rest.iter().any(|c| c.is_uppercase());
    if rules.caps_lock && first.is_lowercase() && !any_small {
        let last = rest.len();
        let inverted = |(at, c): (usize, &char)| if *c == 'Σ' && at == last { 'ς' } else { small(*c, language) };
        return Some(std::iter::once(capital(*first, language)?).chain(word.iter().skip(1).enumerate().map(inverted)).collect());
    }
    let dutch_ij = language.is_dutch() && (*first, *second) == ('I', 'J');
    if rules.two_initial_capitals && first.is_uppercase() && any_small && !any_capital && !dutch_ij {
        return Some([*first, small(*second, language)].iter().chain(rest).collect());
    }
    None
}

/// Whether a word at `start` begins a sentence: at the start of the paragraph or of a line, and after white space that follows a full stop, a semicolon, an exclamation mark
/// or a question mark. No sentence ends at an ellipsis, an initial (`J.`) or a listed abbreviation.
///
/// Adapted from WordCraft's `starts_sentence` (`docs/provenance.md`).
fn starts_sentence(draft: &Draft, start: usize, exceptions: &Exceptions) -> bool {
    let before = draft.before().get(..start).unwrap_or_default();
    let Some(last) = before.iter().rposition(|c| !c.is_whitespace()) else {
        return draft.opens_paragraph() || before.iter().any(|c| is_line_break(*c));
    };
    let (text, gap) = before.split_at_checked(last.saturating_add(1)).unwrap_or_default();
    if gap.is_empty() || gap.iter().any(|c| is_line_break(*c)) {
        return !gap.is_empty();
    }
    // French puts a no-break space before the closing mark.
    let closes = |c: &char| is_quote(*c) || matches!(c, ')' | ']' | '\u{a0}');
    let text = text.get(..text.iter().rposition(|c| !closes(c)).map_or(0, |at| at.saturating_add(1))).unwrap_or_default();
    match text {
        [.., '.', '.'] => false,
        [.., '.'] => {
            let token = text.rsplit(|c| c.is_whitespace()).next().unwrap_or_default();
            let opens = |c: &char| is_quote(*c) || matches!(c, '(' | '[');
            let token = token.get(token.iter().take_while(|c| opens(c)).count()..).unwrap_or_default();
            let initial = matches!(token, [letter, _] if letter.is_uppercase());
            !initial && !exceptions.is_abbreviation(&token.iter().collect::<String>())
        }
        [.., ';' | '!' | '?'] => true,
        _ => false,
    }
}

/// Whether the word at `start` is a plain word in small letters: not `iPhone`, the start of an address, or a single letter before a full stop or a bracket, which is the
/// mark of a list or an abbreviation.
fn may_take_capital(draft: &Draft, start: usize) -> bool {
    let text = draft.before().get(start..).unwrap_or_default();
    let word: String = text.iter().take_while(|c| is_letter(**c)).collect();
    let alone = text.iter().all(|c| is_letter(*c));
    let mark = alone && word.chars().nth(1).is_none() && matches!(draft.typed(), '.' | ')');
    let address = alone && (draft.typed() == '@' || ADDRESSES.contains(&word.as_str()));
    word.starts_with(char::is_lowercase) && !word.contains(char::is_uppercase) && !mark && !address
}

/// Makes the letter at `start` a capital, and both letters of the Dutch `ij`.
fn capitalize(draft: &mut Draft, start: usize, language: &Language) {
    let word = draft.before().get(start..).unwrap_or_default();
    if language.is_dutch() && word.starts_with(&['i', 'j']) {
        draft.replace(start..start.saturating_add(2), "IJ");
    } else if let Some(up) = word.first().and_then(|c| capital(*c, language)) {
        draft.replace(start..start.saturating_add(1), &up.to_string());
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/capitals/tests.rs"]
mod tests;
