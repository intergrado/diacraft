//! Ranking commands against a query.
//!
//! A candidate matches when every word of the query is the start of a word of its label, of its place (the labels of its tab and group), or of one of its keywords, in the
//! display language or in English (so `bold` finds a command whose label is `Fett`). The order: a label that starts with the query; then a label that holds every word;
//! then the rest. Ties go to the command run from search most recently, then to the host's own order, then to the position given.
//!
//! A query that nothing matches so is read once more: a word of five letters or more then also counts when one edit makes it the start of a word (
//! [`crate::near`]), and such a hit is [`MatchKind::Near`]. At most [`MAX_SCORED`] candidates are looked at, each folded once, and the work is linear in the candidates
//! times the words of the query.

use crate::MAX_SCORED;
use crate::fold::{Casing, QueryWord, fold, words};
use crate::near::NearWord;

/// What a command is in English, so that an English word finds a command whose label is translated.
#[derive(Clone, Copy, Debug, Default)]
pub struct English<'a> {
    /// The English label.
    pub label: &'a str,
    /// The English place (tab and group).
    pub place: &'a [&'a str],
    /// The English keywords.
    pub keywords: &'a [&'a str],
}

/// A command to rank.
#[derive(Clone, Copy, Debug, Default)]
pub struct Candidate<'a> {
    /// The label in the display language.
    pub label: &'a str,
    /// The place: the labels of its tab and group.
    pub place: &'a [&'a str],
    /// Its keywords.
    pub keywords: &'a [&'a str],
    /// The English label, place and keywords, when the display language is not English.
    pub english: Option<English<'a>>,
    /// Where it is in the host's order (ribbon order, then the registry's).
    pub order: u32,
    /// How recently it was run from search: 0 the last one, 1 the one before, `None` never.
    pub recent: Option<u32>,
}

/// How a hit matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchKind {
    /// The label starts with the query.
    LabelStart,
    /// Every word was found in the label.
    Label,
    /// Some word was found only through the keywords or the place.
    Other,
    /// Some word was found only with one small typo, and nothing matched without.
    Near,
}

/// A candidate that matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Its index in the candidates given.
    pub index: usize,
    /// How it matched.
    pub kind: MatchKind,
}

/// The words of a candidate, folded once: its labels, and its place and keywords (with the English ones).
struct Folded {
    label: String,
    english_label: String,
    others: Vec<String>,
}

/// The candidates that match `query`, best first, at most `limit`.
pub fn rank(query: &str, candidates: &[Candidate<'_>], casing: Casing, limit: usize) -> Vec<Hit> {
    let query = QueryWord::of(query, casing);
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let near: Vec<Vec<NearWord<'_>>> = query.iter().map(|q| q.foldings().filter_map(NearWord::of).collect()).collect();
    // The candidates read, kept for the second reading, which only a search that finds nothing and holds a word that can be near needs.
    let keep = near.iter().any(|foldings| !foldings.is_empty());
    let mut read: Vec<Folded> = Vec::new();
    let mut hits: Vec<(Hit, u32, u32)> = Vec::new();
    for (index, candidate) in candidates.iter().take(MAX_SCORED).enumerate() {
        let text = fold_candidate(candidate, casing);
        match classify(&query, &text) {
            Some(kind) => hits.push(sortable(candidate, Hit { index, kind })),
            None if keep && hits.is_empty() => read.push(text),
            None => {}
        }
    }
    if hits.is_empty() {
        for (index, (candidate, text)) in candidates.iter().zip(&read).enumerate() {
            if is_near(&query, &near, text) {
                hits.push(sortable(candidate, Hit { index, kind: MatchKind::Near }));
            }
        }
    }
    hits.sort_by_key(|(hit, recent, order)| (hit.kind, *recent, *order, hit.index));
    hits.into_iter().take(limit).map(|(hit, _, _)| hit).collect()
}

/// A hit with what it is sorted by besides its kind: how recently the command was run, and the host's order.
fn sortable(candidate: &Candidate<'_>, hit: Hit) -> (Hit, u32, u32) {
    (hit, candidate.recent.unwrap_or(u32::MAX), candidate.order)
}

/// The words of a candidate, folded: its own by `casing`, the English ones by the default casing.
fn fold_candidate(candidate: &Candidate<'_>, casing: Casing) -> Folded {
    let label = fold(candidate.label, casing);
    let english_label = candidate.english.map(|e| fold(e.label, Casing::Standard)).unwrap_or_default();
    let mut others: Vec<String> = folded_words(candidate.place, casing);
    others.extend(folded_words(candidate.keywords, casing));
    if let Some(e) = candidate.english {
        others.extend(folded_words(e.place, Casing::Standard));
        others.extend(folded_words(e.keywords, Casing::Standard));
    }
    Folded { label, english_label, others }
}

/// The words of some texts, folded.
fn folded_words(texts: &[&str], casing: Casing) -> Vec<String> {
    texts.iter().flat_map(|t| words(&fold(t, casing)).map(str::to_owned).collect::<Vec<_>>()).collect()
}

/// How a candidate matches the words of a query as they are typed, or `None` when it does not.
fn classify(query: &[QueryWord], folded: &Folded) -> Option<MatchKind> {
    let label_runs: Vec<&str> = words(&folded.label).collect();
    let english_runs: Vec<&str> = words(&folded.english_label).collect();
    let in_label = |q: &QueryWord| label_runs.iter().chain(&english_runs).any(|w| q.starts(w));
    let in_other = |q: &QueryWord| folded.others.iter().any(|w| q.starts(w));
    if !query.iter().all(|q| in_label(q) || in_other(q)) {
        return None;
    }
    if starts_with_query(&label_runs, query) || starts_with_query(&english_runs, query) {
        return Some(MatchKind::LabelStart);
    }
    Some(if query.iter().all(in_label) { MatchKind::Label } else { MatchKind::Other })
}

/// Whether every word of the query is the start of a word of the candidate, or is one edit from it.
fn is_near(query: &[QueryWord], near: &[Vec<NearWord<'_>>], folded: &Folded) -> bool {
    query.iter().zip(near).all(|(q, near)| {
        words(&folded.label)
            .chain(words(&folded.english_label))
            .chain(folded.others.iter().map(String::as_str))
            .any(|w| q.starts(w) || near.iter().any(|n| n.starts(w)))
    })
}

/// Whether the words of a label begin with the words of the query, one for one.
fn starts_with_query(label: &[&str], query: &[QueryWord]) -> bool {
    query.len() <= label.len() && label.iter().zip(query).all(|(word, q)| q.foldings().any(|typed| word.starts_with(typed)))
}
