//! What the search counts as it goes.

use diacraft_help::near::NearWord;

use super::budget::Budget;
use super::query::Marks;
use super::{By, Entry, Held, Match, Matched, Query};

/// The most bytes of one search-words cell that are read; the rest of it is not looked at.
pub const MAX_KEYWORD_BYTES: usize = 4_096;

/// What the search counts as it goes.
pub(super) struct Collector<'q> {
    pub(super) matches: usize,
    /// The masters that matched only with a small typo, while no master has matched as typed.
    pub(super) near_matches: usize,
    pub(super) searched: usize,
    pub(super) tokens: u64,
    pub(super) bytes: usize,
    pub(super) keywords_cut: usize,
    pub(super) budget: Budget,
    /// The rules of the query words that may be near.
    near_words: Vec<Option<NearWord<'q>>>,
    /// Whether a master has matched as typed: no master is compared for a near word from then on, and no near one is held.
    exact: bool,
}

impl<'q> Collector<'q> {
    pub(super) fn new(query: &'q Query) -> Collector<'q> {
        Collector {
            matches: 0,
            near_matches: 0,
            searched: 0,
            tokens: 0,
            bytes: 0,
            keywords_cut: 0,
            budget: Budget::new(),
            near_words: query.near_words(),
            exact: false,
        }
    }

    /// Whether a master has matched as typed.
    pub(super) fn exact(&self) -> bool {
        self.exact
    }

    /// Reads one master: `name` and its own search words `keywords`, and then, if those do not decide, the subject words of its stencil → whether it matches, and by what.
    /// A master that does not match as typed may match with a small typo in a word, while no master has matched as typed. Charged first; `None` when the
    /// budget is out (nothing was read).
    pub(super) fn look(&mut self, query: &Query, name: &str, keywords: &[&str], subject: &str) -> Option<Option<Match>> {
        let (bytes, was_cut) = bytes_of(name, keywords);
        // A stencil's subject words are DiaCraft's own and short: they are never cut.
        let bytes = bytes.saturating_add(subject.len());
        if !self.budget.charge(bytes) {
            return None;
        }
        self.searched += 1;
        self.bytes = self.bytes.saturating_add(bytes);
        self.keywords_cut += usize::from(was_cut);
        let near = (!self.exact).then_some(self.near_words.as_slice());
        let mut marks = Marks::default();
        let mut decided = query.read(name, near, &mut marks, &mut self.tokens);
        for k in keywords {
            if decided {
                break;
            }
            decided = query.read(cut(k, MAX_KEYWORD_BYTES), near, &mut marks, &mut self.tokens);
        }
        if query.decided(marks.exact) {
            return Some(Some(Match::Exact(By::OwnWords)));
        }
        let near_by_own_words = query.decided(marks.near);
        query.read(subject, near, &mut marks, &mut self.tokens);
        if query.decided(marks.exact) {
            return Some(Some(Match::Exact(By::SubjectWords)));
        }
        // Without the rules, `near` holds what `exact` does, which did not decide.
        Some(if near_by_own_words { Some(Match::Near(By::OwnWords)) } else { query.decided(marks.near).then_some(Match::Near(By::SubjectWords)) })
    }

    /// Counts a match and holds it, to be put in order and listed when the whole search is done. The first match of the words as typed closes the store of near ones and
    /// empties that of the stencil read.
    pub(super) fn hold<'a>(&mut self, held: &mut Matched<'a>, master: Entry<'a>, matched: Match) {
        match matched {
            Match::Exact(by) => {
                if !self.exact {
                    self.exact = true;
                    held.near = Vec::new();
                }
                self.matches += 1;
                held.exact.push(Held { master, by });
            }
            Match::Near(by) => {
                self.near_matches += 1;
                held.near.push(Held { master, by });
            }
        }
    }
}
/// `text` cut to at most `most` bytes, at a character.
pub(in crate::stencil) fn cut(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    text.get(..text.floor_char_boundary(most)).unwrap_or("")
}

/// The bytes the search would read of a master with this name and these search words, and whether any search words were cut.
fn bytes_of(name: &str, keywords: &[&str]) -> (usize, bool) {
    let mut bytes = name.len();
    let mut was_cut = false;
    for k in keywords {
        bytes = bytes.saturating_add(k.len().min(MAX_KEYWORD_BYTES));
        was_cut |= k.len() > MAX_KEYWORD_BYTES;
    }
    (bytes, was_cut)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/catalogue/search/collector/tests.rs"]
mod tests;
