//! What is looked for: the different words of a query, and whether all of them or any one decides.

use std::ops::ControlFlow;

use diacraft_help::near::NearWord;

use super::{MAX_QUERY_CHARS, QueryProblem};

/// The most different words a query holds.
pub const MAX_QUERY_WORDS: usize = 16;
/// The longest word of a query, in characters. A longer word of a master is not compared (no query word can equal it).
pub const MAX_WORD_CHARS: usize = 64;

/// What is looked for: the different words of a query, and whether all of them or any one decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Query {
    pub(super) words: Vec<String>,
    all: bool,
}

/// Which words of a query a master's texts have, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// Those found as they are typed.
    pub(super) exact: u32,
    /// Those found as they are typed or with one small typo.
    pub(super) near: u32,
}

/// A word of a text.
enum Word<'a> {
    /// The word, in lower case.
    Fits(&'a str),
    /// A word of more than [`MAX_WORD_CHARS`] characters, which is not given.
    TooLong,
}

impl Query {
    /// The query `text` makes; `all` is AND, and `false` is OR.
    pub(crate) fn parse(text: &str, all: bool) -> Result<Query, QueryProblem> {
        // A text of more than the longest query is refused after a look at its first characters only.
        if text.chars().nth(MAX_QUERY_CHARS).is_some() {
            return Err(QueryProblem::TooLong);
        }
        let mut words: Vec<String> = Vec::new();
        let mut problem = None;
        let _ = each_word(text, |word| match word {
            Word::TooLong => {
                problem = Some(QueryProblem::WordTooLong);
                ControlFlow::Break(())
            }
            Word::Fits(w) => {
                if !words.iter().any(|known| known == w) {
                    if words.len() >= MAX_QUERY_WORDS {
                        problem = Some(QueryProblem::TooManyWords);
                        return ControlFlow::Break(());
                    }
                    words.push(w.to_owned());
                }
                ControlFlow::Continue(())
            }
        });
        if let Some(problem) = problem {
            return Err(problem);
        }
        if words.is_empty() {
            return Err(QueryProblem::NoWords);
        }
        Ok(Query { words, all })
    }

    /// The different words, in lower case, in the order they were given.
    pub(crate) fn words(&self) -> &[String] {
        &self.words
    }

    /// Whether every word must be found (AND), and not any one (OR).
    pub(crate) fn is_all(&self) -> bool {
        self.all
    }

    /// For each word, the rule of a near word, if it has one: the words are lower case already, and keep their accents as this search reads them.
    pub(super) fn near_words(&self) -> Vec<Option<NearWord<'_>>> {
        self.words.iter().map(|w| NearWord::of(w)).collect()
    }

    /// The bits of the query's words that `text` holds, added to `marks`; stops at once when the words as they are typed decide the master. With `near`
    /// (the rules of [`Query::near_words`]) a word that is one edit from a query word is marked as near too, which never ends the reading. Returns
    /// whether the master is decided by the words as typed.
    pub(super) fn read(&self, text: &str, near: Option<&[Option<NearWord<'_>>]>, marks: &mut Marks, tokens: &mut u64) -> bool {
        let flow = each_word(text, |word| {
            if let Word::Fits(w) = word {
                *tokens = tokens.saturating_add(1);
                for (i, known) in self.words.iter().enumerate() {
                    let bit = 1_u32 << i;
                    if known == w {
                        marks.exact |= bit;
                        marks.near |= bit;
                    } else if marks.near & bit == 0 && near.and_then(|rules| rules.get(i).copied().flatten()).is_some_and(|rule| rule.is(w)) {
                        marks.near |= bit;
                    }
                }
                if self.decided(marks.exact) {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
        flow.is_break()
    }

    /// Whether the words found decide that the master matches.
    pub(super) fn decided(&self, mask: u32) -> bool {
        if self.all {
            // `words.len() <= MAX_QUERY_WORDS`, so the shift cannot overflow.
            mask == (1_u32 << self.words.len()) - 1
        } else {
            mask != 0
        }
    }
}

/// The letter that stands for `c` in every case: the dotted capital and the dotless small i of Turkish and Azerbaijani are an `i`, as a stencil says no language by which
/// `I` would be the capital of one of them and not of the other. Unicode's default lower case of `İ` is two characters, which no typed `i` equals.
fn letter_of_any_case(c: char) -> char {
    if matches!(c, 'İ' | 'ı') { 'i' } else { c }
}

/// Calls `f` with each word of `text`, in order, until it says [`ControlFlow::Break`]. **One pass over the text, and one buffer** that holds at most one word
/// ([`MAX_WORD_CHARS`] characters): no allocation for a word, and a word of a million letters costs a pass over its letters and no more memory.
fn each_word<B>(text: &str, mut f: impl FnMut(Word<'_>) -> ControlFlow<B>) -> ControlFlow<B> {
    let mut buffer = String::with_capacity(MAX_WORD_CHARS * 2);
    let (mut chars, mut over) = (0_usize, false);
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() {
            if chars < MAX_WORD_CHARS {
                buffer.extend(letter_of_any_case(c).to_lowercase());
                chars += 1;
            } else {
                over = true;
            }
            continue;
        }
        if over {
            f(Word::TooLong)?;
        } else if chars > 0 {
            f(Word::Fits(&buffer))?;
        }
        buffer.clear();
        (chars, over) = (0, false);
    }
    ControlFlow::Continue(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/catalogue/search/query/tests.rs"]
mod tests;
