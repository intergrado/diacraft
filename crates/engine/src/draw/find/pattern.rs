//! What Find looks for: the typed text read into a [`Pattern`], and the search of one string for it (the inventory's
//!). The special characters, their spelling, which is ours, and what the Options boxes do are in `docs/commands/text.md`, "Find and
//! Replace".
//!
//! A search is charged to a [`Work`] before it is done, a step for each character it passes and each character it compares, and refused in words past
//! the limit. The pattern is at most [`MAX_PATTERN_CHARS`] characters, and the worst text for the plain loop (a long run of the pattern's first
//! character) is charged for what it costs, so a hostile pattern and text cannot take long. A pattern that is plain text and matches case, width and
//! Kana is found by `str::find`, which is linear.

mod options;
mod reader;
mod width;
mod work;

pub use options::Options;
pub use work::Work;

use reader::read;
use width::voiced;

/// The most characters of a pattern.
pub const MAX_PATTERN_CHARS: usize = 1_024;

/// A search that would pass its [`Work`]'s limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

/// A character of a pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    /// This character, folded as the pattern's [`Options`] say.
    Lit(char),
    /// Any one character (a half-width letter and its sound mark are one).
    Any,
}

/// A pattern, with the options that decide what matches it.
#[derive(Clone, Debug)]
pub struct Pattern {
    toks: Vec<Tok>,
    /// The text of the pattern when it is plain characters and matches case, width and Kana: the search is `str::find`.
    literal: Option<String>,
    options: Options,
}

impl Pattern {
    /// The pattern `what` names, folded once as `options` say. Refused in words when it is empty or longer than [`MAX_PATTERN_CHARS`] characters.
    pub fn parse(what: &str, options: Options) -> Result<Pattern, String> {
        let mut toks: Vec<Tok> = Vec::new();
        let mut rest = what;
        while let Some((tok, after)) = next_tok(rest, options) {
            if toks.len() >= MAX_PATTERN_CHARS {
                return Err(format!("`what` must be at most {MAX_PATTERN_CHARS} characters"));
            }
            toks.push(tok);
            rest = after;
        }
        if toks.is_empty() {
            return Err("`what` must hold something to find".to_owned());
        }
        let exact = options.match_case && options.match_width && options.match_kana;
        let literal = (exact && toks.iter().all(|t| matches!(t, Tok::Lit(_)))).then(|| {
            toks.iter()
                .filter_map(|t| match t {
                    Tok::Lit(c) => Some(*c),
                    Tok::Any => None,
                })
                .collect::<String>()
        });
        Ok(Pattern { toks, literal, options })
    }

    /// How many characters the pattern has. A match can have more or fewer.
    pub fn len(&self) -> usize {
        self.toks.len()
    }

    /// A pattern is never empty (see [`Pattern::parse`]).
    pub fn is_empty(&self) -> bool {
        self.toks.is_empty()
    }

    /// Whether a run of the text that starts after `prev` and ends before `next` is a match as far as whole words go.
    fn bounded(&self, prev: Option<char>, next: Option<char>) -> bool {
        !self.options.whole_words || (!prev.is_some_and(is_word) && !next.is_some_and(is_word))
    }

    /// Every match in `hay` that starts at the character `from` or after it, in order, as `(start, end)` in characters, `each` being called with it: it answers whether to
    /// go on. The characters before `from` are passed over and counted; a `from` between a half-width letter and its sound mark goes on after the mark.
    /// A search that would pass the budget is refused, and what `each` was given stands.
    pub fn find_in(&self, hay: &str, from: usize, work: &mut Work, mut each: impl FnMut(usize, usize) -> bool) -> Result<(), Refused> {
        // The byte and the character the search is at, and the character before it.
        let (mut byte, mut index) = (0_usize, 0_usize);
        let mut prev: Option<char> = None;
        if from > 0 {
            match hay.char_indices().nth(from) {
                Some((b, at)) => {
                    byte = b;
                    index = from;
                    prev = hay.get(..b).and_then(|h| h.chars().next_back());
                    if !self.options.match_width && prev.is_some_and(|letter| voiced(letter, at).is_some()) {
                        byte = b.saturating_add(at.len_utf8());
                        index = from.saturating_add(1);
                        prev = Some(at);
                    }
                    work.charge(u64::try_from(index).unwrap_or(u64::MAX))?;
                }
                None => {
                    work.charge(u64::try_from(hay.len()).unwrap_or(u64::MAX))?;
                    return Ok(());
                }
            }
        }
        match &self.literal {
            Some(literal) => self.find_literal(literal, hay, (byte, index, prev), work, &mut each),
            None => self.find_general(hay, (byte, index, prev), work, &mut each),
        }
    }

    /// The plain-text case, by `str::find`.
    fn find_literal(
        &self,
        literal: &str,
        hay: &str,
        (mut byte, mut index, mut prev): (usize, usize, Option<char>),
        work: &mut Work,
        each: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<(), Refused> {
        let m = self.toks.len();
        loop {
            let Some(rest) = hay.get(byte..) else { return Ok(()) };
            let Some(found) = rest.find(literal) else {
                work.charge(u64::try_from(rest.len()).unwrap_or(u64::MAX))?;
                return Ok(());
            };
            // `str::find` scans bytes; what is charged is the bytes it passed and the characters counted after.
            work.charge(u64::try_from(found).unwrap_or(u64::MAX).saturating_add(u64::try_from(literal.len()).unwrap_or(u64::MAX)))?;
            let before = rest.get(..found).unwrap_or("");
            let start = index.saturating_add(before.chars().count());
            let prev_here = before.chars().next_back().or(prev);
            let after_at = found.saturating_add(literal.len());
            let next = rest.get(after_at..).and_then(|r| r.chars().next());
            if self.bounded(prev_here, next) {
                let end = start.saturating_add(m);
                if !each(start, end) {
                    return Ok(());
                }
                byte = byte.saturating_add(after_at);
                index = end;
                prev = literal.chars().next_back();
            } else {
                // Not a match here: go on from the second character of the run found.
                let first = rest.get(found..).and_then(|r| r.chars().next()).map_or(1, char::len_utf8);
                byte = byte.saturating_add(found).saturating_add(first);
                index = start.saturating_add(1);
                prev = rest.get(found..).and_then(|r| r.chars().next());
            }
        }
    }

    /// Every other case: a loop over the characters as [`read`] gives them.
    fn find_general(
        &self,
        hay: &str,
        (mut byte, mut index, mut prev): (usize, usize, Option<char>),
        work: &mut Work,
        each: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<(), Refused> {
        let Some(&first) = self.toks.first() else { return Ok(()) };
        loop {
            let Some(rest) = hay.get(byte..) else { return Ok(()) };
            let Some(head) = read(rest, self.options) else { return Ok(()) };
            work.charge(steps(head.chars))?;
            if tok_matches(first, head.ch)
                && let Some((chars, bytes)) = self.run_at(rest, work)?
                && self.bounded(prev, rest.get(bytes..).and_then(|r| r.chars().next()))
            {
                let end = index.saturating_add(chars);
                if !each(index, end) {
                    return Ok(());
                }
                byte = byte.saturating_add(bytes);
                index = end;
                prev = rest.get(..bytes).and_then(|r| r.chars().next_back());
                continue;
            }
            byte = byte.saturating_add(head.bytes);
            index = index.saturating_add(head.chars);
            prev = rest.get(..head.bytes).and_then(|r| r.chars().next_back());
        }
    }

    /// The characters and bytes of the text that the whole pattern takes at the start of `rest`, or `None` when it is not there. Each character compared is
    /// charged.
    fn run_at(&self, rest: &str, work: &mut Work) -> Result<Option<(usize, usize)>, Refused> {
        let (mut chars, mut bytes) = (0_usize, 0_usize);
        for &tok in &self.toks {
            let Some(unit) = rest.get(bytes..).and_then(|r| read(r, self.options)) else {
                work.charge(1)?;
                return Ok(None);
            };
            work.charge(steps(unit.chars))?;
            if !tok_matches(tok, unit.ch) {
                return Ok(None);
            }
            chars = chars.saturating_add(unit.chars);
            bytes = bytes.saturating_add(unit.bytes);
        }
        Ok(Some((chars, bytes)))
    }
}

/// The first token of `rest` and what follows it: a caret and the letter of a special character are one token, else it is the next character as [`read`]
/// gives it, so a wildcard ends the run before it.
fn next_tok(rest: &str, options: Options) -> Option<(Tok, &str)> {
    if let Some(after) = rest.strip_prefix('^') {
        let mut letters = after.chars();
        let special = match letters.next() {
            Some('t') => Some(Tok::Lit('\t')),
            Some('l') => Some(Tok::Lit('\u{2028}')),
            Some('-') => Some(Tok::Lit('\u{ad}')),
            Some('?') => Some(Tok::Any),
            Some('^') => Some(Tok::Lit('^')),
            _ => None,
        };
        return Some(special.map_or((Tok::Lit('^'), after), |tok| (tok, letters.as_str())));
    }
    let unit = read(rest, options)?;
    Some((Tok::Lit(unit.ch), rest.get(unit.bytes..)?))
}

/// Whether the token matches the folded character `c`.
fn tok_matches(tok: Tok, c: char) -> bool {
    match tok {
        Tok::Any => true,
        Tok::Lit(l) => l == c,
    }
}

/// The steps that `chars` characters of the text cost.
fn steps(chars: usize) -> u64 {
    u64::try_from(chars).unwrap_or(u64::MAX)
}

/// Whether `c` is a word character for Find whole words only: a letter, a digit or `_`.
pub(crate) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/find/pattern/tests.rs"]
mod tests;
