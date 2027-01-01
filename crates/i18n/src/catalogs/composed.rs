//! A text that no row fits whole, put together of texts that do: two sentences or two notes, the names a sentence is about after it, a word of a kind in brackets, a file's
//! name before a reason.
//!
//! **Every part but a name must have a row**: a text that is half in another language is worse than one in English. A text is cut at a bounded number of places and to a bounded
//! depth, and one [`Budget`] of lookups and matching steps holds for the whole of it, the reasons inside its values among them, so that a hostile text costs no more than one that
//! is looked up once.

mod budget;

pub(super) use budget::Budget;

use crate::limits::MAX_REASON_BYTES;

/// The most texts inside one another that are taken apart.
pub(super) const MOST_DEPTH: usize = 4;

/// The most letters of the ending of a file's name.
const MOST_ENDING: usize = 8;

/// The marks a translation may end with, which take no full stop after them.
const END_MARKS: [char; 8] = ['.', '!', '?', ':', '\u{2026}', '\u{3002}', '\u{ff01}', '\u{ff1f}'];

/// The words to take apart, and the budget they are looked up within.
pub(super) struct Parts<'a> {
    pub(super) whole: &'a Whole<'a>,
    pub(super) budget: &'a Budget,
}

/// One lookup of a whole text: its row's words with the values, or `None` when no row fits.
pub(super) type Whole<'a> = dyn Fn(&str) -> Option<String> + 'a;

impl Parts<'_> {
    /// `english` in the words of the rows, taken apart to at most `depth` more levels; `None` when a part has no row.
    pub(super) fn say(&self, english: &str, depth: usize) -> Option<String> {
        // A text that failed with as many levels fails again: a lookup is not spent on it twice, so that the budget lasts for the cuts that are still to be tried.
        if self.budget.has_failed(english, depth) || !self.budget.take_lookup() {
            return None;
        }
        let said = self.whole_or_parted(english, depth);
        if said.is_none() {
            self.budget.note_failure(english, depth);
        }
        said
    }

    /// The one row that says all of `english`, or its parts.
    fn whole_or_parted(&self, english: &str, depth: usize) -> Option<String> {
        if let Some(said) = (self.whole)(english) {
            return Some(said);
        }
        // A text past the limit of a lookup is matched with an exact row alone, and is never cut.
        let depth = depth.checked_sub(1).filter(|_| english.len() <= MAX_REASON_BYTES)?;
        self.sentences(english, depth)
            .or_else(|| self.named(english, depth))
            .or_else(|| self.stopped(english, depth))
            .or_else(|| self.capitalised(english, depth))
            .or_else(|| self.after_file(english, depth))
    }

    /// Two sentences (`A. B.`), two notes (`a; b`) or a label and what is said of it (`a: b`), each said in turn.
    fn sentences(&self, english: &str, depth: usize) -> Option<String> {
        cuts(english, &[". ", "; ", ": "]).find_map(|(at, mark)| {
            let (head, tail) = (english.get(..at)?, english.get(at.checked_add(mark.len())?..)?);
            let head = if mark == ". " { english.get(..=at)? } else { head };
            let head = self.say(head, depth)?;
            let tail = self.say(tail, depth)?;
            let between = match mark {
                ". " if head.ends_with('\u{3002}') => "",
                ". " => " ",
                other => other,
            };
            Some(format!("{head}{between}{tail}"))
        })
    }

    /// A sentence with the names it is about after it, ` (a, b)` or `: a, b`, or with a class word in brackets: the sentence is said, the names stay.
    fn named(&self, english: &str, depth: usize) -> Option<String> {
        let (body, stop) = english.strip_suffix('.').map_or((english, false), |body| (body, true));
        cuts(body, &[" (", ": "]).find_map(|(at, mark)| {
            let (head, names) = (body.get(..at)?, body.get(at..)?);
            if head.is_empty() || (mark == " (" && !names.ends_with(')')) {
                return None;
            }
            let said = self.say(head, depth)?;
            let out = format!("{said}{names}");
            Some(if stop { ended(out, &said) } else { out })
        })
    }

    /// A sentence with a full stop that its row lacks.
    fn stopped(&self, english: &str, depth: usize) -> Option<String> {
        let body = english.strip_suffix('.')?;
        let said = self.say(body, depth)?;
        Some(ended(said.clone(), &said))
    }

    /// A sentence that begins with a capital where its row does not.
    fn capitalised(&self, english: &str, depth: usize) -> Option<String> {
        let mut letters = english.chars();
        let first = letters.next().filter(|first| first.is_uppercase())?;
        let lower: String = first.to_lowercase().chain(letters).collect();
        let said = self.say(&lower, depth)?;
        let mut rest = said.chars();
        rest.next().map(|first| first.to_uppercase().chain(rest).collect())
    }

    /// The name of a file before what is said of it: the name stays, the rest is said.
    fn after_file(&self, english: &str, depth: usize) -> Option<String> {
        let (name, rest) = english.split_once(": ").filter(|(name, _)| is_file_name(name))?;
        Some(format!("{name}: {}", self.say(rest, depth)?))
    }
}

/// The places where one of `marks` stands in `text`, with the mark, from the left.
fn cuts<'a>(text: &'a str, marks: &'a [&'a str]) -> impl Iterator<Item = (usize, &'a str)> {
    text.char_indices()
        .filter_map(move |(at, _)| marks.iter().find(|mark| text.get(at..).is_some_and(|rest| rest.starts_with(**mark))).map(|mark| (at, *mark)))
}

/// Whether `value`, what a place of a row would hold, has the joint of two notes in it: a semicolon, or a full stop after two words or more, with a blank after it. What stands in
/// quotation marks or backticks is a name and has none.
pub(super) fn holds_two_notes(value: &str) -> bool {
    let mut is_quoted = false;
    let mut has_blank = false;
    for (at, letter) in value.char_indices() {
        let joins = |mark: &str| value.get(at..).is_some_and(|rest| rest.starts_with(mark));
        match letter {
            '"' | '`' => is_quoted = !is_quoted,
            ';' if !is_quoted && joins("; ") => return true,
            '.' if !is_quoted && has_blank && joins(". ") => return true,
            ' ' => has_blank = true,
            _ => {}
        }
    }
    false
}

/// Whether `name` looks like a file's: it has an ending of letters and digits after its last dot.
fn is_file_name(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, ending)| {
        !stem.is_empty() && (1..=MOST_ENDING).contains(&ending.len()) && ending.chars().all(|c| c.is_ascii_alphanumeric())
    })
}

/// `text` with the full stop of the language of `said` at its end, unless a mark ends it: a Chinese or Japanese sentence ends with its own.
fn ended(mut text: String, said: &str) -> String {
    if !text.ends_with(END_MARKS) {
        text.push(if said.ends_with(is_ideographic) { '\u{3002}' } else { '.' });
    }
    text
}

/// Whether `letter` is of Chinese or Japanese writing: kana, an ideograph, or one of the brackets that close words of them.
fn is_ideographic(letter: char) -> bool {
    matches!(letter, '\u{3005}'..='\u{3011}' | '\u{3041}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ff09}')
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/i18n/src/catalogs/composed/tests.rs"]
mod tests;
