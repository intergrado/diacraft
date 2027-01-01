//! The words for the shapes that a command passed over: why each was, and how to free it ([`super::CLEAR_LOCK`] says what [`with_clear_lock`] adds).

use super::{Lock, Passed, Why};
use crate::draw::Problem;

/// The words for the phases that a delete left so that their flowchart keeps one: no lock is named, for none is on.
const LAST_PHASE: &str = crate::said!(
    "A cross-functional flowchart keeps at least one phase, so its last separator is not deleted. To remove the flowchart, delete its frame."
);

/// The shapes a route names one at a time, as `shape.move` names them: one shape by its name and why, and "so it was not `done`"; several, up to five named with why, and
/// how many more. The phases that a flowchart keeps ([`Why::LastPhase`]) have a sentence of their own after them, and a callout and a list that no lock keeps have one each before them. `None` when none was passed over.
pub fn passed_words(passed: &[Passed], done: &str) -> Option<String> {
    said(passed, done, false)
}

/// Whether every shape of `passed` stayed for a lock against deletion alone, so that a window says nothing of them (a program still reads `locked` and
/// `says`). `false` when none was passed over.
pub fn kept_for_delete_lock(passed: &[Passed]) -> bool {
    !passed.is_empty() && passed.iter().all(|p| matches!(p.why, Why::Own(Lock::Delete) | Why::Holds { lock: Lock::Delete, .. }))
}

/// The refusal of a route every shape of which was passed over: [`passed_words`], and how to free the ones a lock keeps. A route that passes some over and acts on the rest is not refused.
pub(crate) fn refusal(passed: &[Passed], done: &str) -> Problem {
    let nothing = || {
        // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
        with_clear_lock(format!(crate::said!("nothing was {what}"), what = done))
    };
    Problem::failed(said(passed, done, true).unwrap_or_else(nothing))
}

/// `words` with how to free the shapes a lock keeps after them ([`CLEAR_LOCK`]).
pub(crate) fn with_clear_lock(words: String) -> String {
    format!(crate::said!("{why}; a lock is cleared in the Protection dialog or the ShapeSheet"), why = words)
}

/// [`passed_words`], with how to free the shapes where `clear` says so.
fn said(passed: &[Passed], done: &str, clear: bool) -> Option<String> {
    const NAMED: usize = 5;
    // A callout and a list have a sentence of their own, as no lock keeps them: up to five of them, before the others' words.
    let (whole, others): (Vec<Passed>, Vec<Passed>) = passed.iter().cloned().partition(Passed::is_whole_by_kind);
    if !whole.is_empty() {
        let said_of_others = said(&others, done, clear);
        return Some(whole.iter().take(NAMED).map(|p| p.sentence(done)).chain(said_of_others).collect::<Vec<_>>().join(". "));
    }
    let by_lock: Vec<&Passed> = passed.iter().filter(|p| p.why != Why::LastPhase).collect();
    let last = by_lock.len() < passed.len();
    let words = match by_lock.as_slice() {
        [] => return last.then(|| LAST_PHASE.to_owned()),
        [one] => one.sentence(done),
        _ => many(&by_lock, done, NAMED),
    };
    let words = if clear { with_clear_lock(words) } else { words };
    Some(if last { before_last_phase(words) } else { words })
}

/// The words for several shapes passed over, up to `named` of them by name.
fn many(by_lock: &[&Passed], done: &str, named: usize) -> String {
    let list = by_lock.iter().take(named).map(|p| format!("{} ({})", p.name, p.reason())).collect::<Vec<_>>().join(", ");
    match by_lock.len().saturating_sub(named) {
        0 => crate::counted!(
            by_lock.len(),
            // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
            "{n} shape was not {what}, as its lock says: {list}",
            "{n} shapes were not {what}, as their locks say: {list}",
            what = done,
            list = list,
        ),
        more => crate::counted!(
            by_lock.len(),
            // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
            "{n} shape was not {what}, as its lock says: {list}, and {more} more",
            "{n} shapes were not {what}, as their locks say: {list}, and {more} more",
            what = done,
            list = list,
            more = more,
        ),
    }
}

/// `words`, and then the sentence of the phases that a flowchart keeps.
fn before_last_phase(words: String) -> String {
    format!(
        crate::said!(
            "{why}. A cross-functional flowchart keeps at least one phase, so its last separator is not deleted. To remove the flowchart, delete its frame."
        ),
        why = words
    )
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/protect/words/tests.rs"]
mod tests;
