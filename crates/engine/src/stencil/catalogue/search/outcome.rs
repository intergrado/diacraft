//! What a search found, and what it cost.

use super::{Group, MAX_KEYWORD_BYTES, MAX_SEARCHED_BYTES, MAX_SEARCHED_MASTERS, Stop};

/// The most stencils with matches and no place in the list that a note names.
pub(super) const NAMED_LEFT_OUT: usize = 3;
/// The characters of a stencil's name a note shows: a file gives its own, and three of them leave the note short enough to be read whole.
const NAME_SHOWN: usize = 64;

/// What a search found, and what it cost.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub groups: Vec<Group>,
    /// All the masters that matched, listed or not: those of the words as typed, or, when there is none, the near ones.
    pub matches: usize,
    /// Whether the answer is made of near matches.
    pub near: bool,
    /// The masters in `groups`: at most [`MAX_LISTED`](crate::stencil::catalogue::search::MAX_LISTED).
    pub listed: usize,
    /// All the stencils that hold a match; those with no group got no place in the list.
    pub stencils_matched: usize,
    /// The names of the first stencils that got no place, in the order of the groups: at most three.
    pub left_out: Vec<String>,
    /// The masters looked at.
    pub searched: usize,
    /// The masters of all the stencils: what `searched` falls short of when the search stopped.
    pub total: usize,
    /// Why the search stopped before the last master, if it did.
    pub stopped: Option<Stop>,
    /// Whether the rows of the masters are still to come (the browser): only the stencils the program came with were searched then.
    pub lacks_rows: bool,
    /// The words compared with the query's: the work, counted.
    pub tokens: u64,
    /// The bytes of names and search words charged.
    pub bytes: usize,
    /// The masters whose search words were longer than [`MAX_KEYWORD_BYTES`] and were read to there.
    pub keywords_cut: usize,
}

impl Outcome {
    /// The stencils that hold a match and have no group: the list was full before it came to them.
    pub fn stencils_left_out(&self) -> usize {
        self.stencils_matched.saturating_sub(self.groups.len())
    }

    /// What the search says in words about itself: nothing when it was whole and everything was listed.
    pub fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        if self.lacks_rows {
            notes.push(crate::said!("only the stencils this program came with were searched: the list of the other shapes is not loaded").to_owned());
        }
        if let Some(stop) = self.stopped {
            notes.push(self.stopped_words(stop));
        }
        if self.matches > self.listed {
            notes.push(self.cut_list_words());
        }
        if self.keywords_cut > 0 {
            notes.push(format!(
                crate::said!("{masters} masters have search words longer than {most} bytes, of which the first {most} bytes were read"),
                masters = self.keywords_cut,
                most = &MAX_KEYWORD_BYTES
            ));
        }
        notes
    }

    /// Why the search stopped before the last master, in words.
    fn stopped_words(&self, stop: Stop) -> String {
        match stop {
            Stop::Masters => format!(
                crate::said!(
                    "the search looked at {searched} of {total} masters and stopped: it reads at most {most} masters, so the masters after them were not searched; open fewer stencils or close the large ones"
                ),
                searched = self.searched,
                total = self.total,
                most = &MAX_SEARCHED_MASTERS
            ),
            Stop::Bytes => format!(
                crate::said!(
                    "the search looked at {searched} of {total} masters and stopped: it reads at most {most} MiB of names and search words, so the masters after them were not searched; open fewer stencils or close the large ones"
                ),
                searched = self.searched,
                total = self.total,
                most = MAX_SEARCHED_BYTES / (1024 * 1024)
            ),
        }
    }

    /// What the search says of a list that was cut: how many matched and were listed, and which stencils got no place.
    fn cut_list_words(&self) -> String {
        let (matches, listed) = (self.matches, self.listed);
        let left = self.stencils_left_out();
        if left == 0 {
            return format!(
                crate::said!("{matches} masters match and {listed} are listed: give more words to narrow the search"),
                matches = &matches,
                listed = &listed
            );
        }
        let names = self.left_out.iter().map(|name| crate::text::shown(name, NAME_SHOWN)).collect::<Vec<_>>().join(", ");
        let rest = left.saturating_sub(self.left_out.len());
        if rest > 0 {
            crate::counted!(
                left,
                "{matches} masters match and {listed} are listed: give more words to narrow the search. {n} stencil with matches is not listed: {names} and {rest} more.",
                "{matches} masters match and {listed} are listed: give more words to narrow the search. {n} stencils with matches are not listed: {names} and {rest} more.",
                matches = &matches,
                listed = &listed,
                names = &names,
                rest = &rest
            )
        } else {
            crate::counted!(
                left,
                "{matches} masters match and {listed} are listed: give more words to narrow the search. {n} stencil with matches is not listed: {names}.",
                "{matches} masters match and {listed} are listed: give more words to narrow the search. {n} stencils with matches are not listed: {names}.",
                matches = &matches,
                listed = &listed,
                names = &names
            )
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/catalogue/search/outcome/tests.rs"]
mod tests;
