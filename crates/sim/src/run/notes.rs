//! What a person should know of a run beside its numbers.

use std::collections::BTreeMap;

use super::plan::Plan;
use super::state::State;
use super::token::{Doing, Token};
use super::{Ended, Limit};
use crate::check::Place;
use crate::ids::{NodeId, Position as _, ProcessId};
use crate::limits::{MAX_DAYS, MAX_EVENTS, MAX_TOKENS};
use crate::results::{Note, NoteKind};
use crate::words::{count, element, process};

/// Days in a year of the run's clock.
const YEAR_DAYS: u64 = 365;

/// What the notes need to know of a process. It counts the whole run, whatever the warm-up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Seen {
    /// The instances that began.
    pub(super) begun: u64,
    /// Those that are complete.
    pub(super) complete: u64,
    /// The tokens that came to an end event at the top.
    pub(super) at_ends: u64,
}

/// What a token waits for that never comes. The order is that of the notes on one element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Wait {
    Join,
    Message,
    Resources,
}

/// The notes of a run that has ended: of the processes, the elements, a limit, and the warm-up. A run that goes on has none.
pub(super) fn notes(plan: &Plan, state: &State) -> Vec<Note> {
    let Some(ended) = state.end.how() else { return Vec::new() };
    let mut notes = Vec::new();
    of_processes(plan, state, &mut notes);
    if state.end.ran_empty() {
        of_waits(plan, state, &mut notes);
    }
    if let Ended::Limit(limit) = ended {
        notes.push(of_limit(limit));
    }
    if plan.warm_up().is_some_and(|warm_up| state.now < warm_up) {
        let words = "The run ended before the warm-up was over. It has no figures.".to_owned();
        notes.push(Note { at: Place::Model, kind: NoteKind::BeforeWarmUp, words });
    }
    notes
}

/// More tokens at the ends of a process than instances of it, and instances that the end of the run cut off.
fn of_processes(plan: &Plan, state: &State, notes: &mut Vec<Note>) {
    for (at, (seen, pool)) in state.seen.iter().zip(&plan.model.processes).enumerate() {
        let at = Place::Process(ProcessId::of(at));
        if seen.at_ends > seen.begun {
            let (began, ends) = (tokens(seen.begun), count(seen.at_ends));
            let words = format!("{began} started in {} and {ends} reached an end event. A split may lack its join.", process(&pool.name));
            notes.push(Note { at, kind: NoteKind::MoreEnds, words });
        }
        let inside = seen.begun.saturating_sub(seen.complete);
        if inside > 0 && !state.end.ran_empty() {
            let were = if inside == 1 { "was" } else { "were" };
            let words = format!("{} {were} still in the process when the run ended.", tokens(inside));
            notes.push(Note { at, kind: NoteKind::Inside, words });
        }
    }
}

/// The tokens that wait for what never comes, element by element.
fn of_waits(plan: &Plan, state: &State, notes: &mut Vec<Note>) {
    let mut waits: BTreeMap<(NodeId, Wait), u64> = BTreeMap::new();
    for (token, wait) in state.live.tokens().filter_map(|token| Some((token, wait(token)?))) {
        *waits.entry((token.node, wait)).or_default() += 1;
    }
    for ((id, wait), number) in waits {
        let Some(node) = plan.node(id) else { continue };
        let (kind, what) = match wait {
            Wait::Join => (NoteKind::WaitAtJoin, "a branch that never comes"),
            Wait::Message => (NoteKind::WaitForMessage, "a message that never comes"),
            Wait::Resources => (NoteKind::WaitForResources, "resources that never come free"),
        };
        let verb = if number == 1 { "waits" } else { "wait" };
        let words = format!("{} {verb} at {} for {what}.", tokens(number), element(node));
        notes.push(Note { at: Place::Node(id), kind, words });
    }
}

/// What `token` waits for, if it waits for something that others bring.
fn wait(token: &Token) -> Option<Wait> {
    match token.doing {
        Doing::Joins { .. } => Some(Wait::Join),
        Doing::Waits | Doing::Races(_) | Doing::Receives { .. } => Some(Wait::Message),
        Doing::Asks { .. } => Some(Wait::Resources),
        Doing::Comes(_) | Doing::Stays | Doing::Works | Doing::Inside(_) => None,
    }
}

fn of_limit(limit: Limit) -> Note {
    let words = match limit {
        Limit::Tokens => format!("The run ended after {} tokens, the most it makes.", count(MAX_TOKENS)),
        Limit::Events => format!("The run ended after {} steps, the most it takes.", count(MAX_EVENTS)),
        Limit::Time => format!("The run ended after {} years, the longest it lasts.", count(MAX_DAYS / YEAR_DAYS)),
    };
    Note { at: Place::Model, kind: NoteKind::Limit, words }
}

/// "1 token", "2 tokens".
fn tokens(number: u64) -> String {
    format!("{} token{}", count(number), if number == 1 { "" } else { "s" })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/notes/tests.rs"]
mod tests;
