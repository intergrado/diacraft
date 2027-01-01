//! The answers of the routes of the locks (the rules are in `draw/protect.rs`): the shapes a lock made a route pass over are listed under
//! `locked`, with the words that say why under `says`, as `shape.move` lists the shapes its move locks held.
//!
//! **The answer form**, built here once: a command a lock refuses whole, so that nothing
//! changed, fails in the lock's words ([`refused_whole`], [`held_whole`], [`shapes_on_locked_layer`]); one refused in part, the rest done, answers `Ok` ([`note`]); one that
//! changes nothing and that no lock passed anything over is no refusal. Each is asked inside the command's own edit, so that the failure puts the (empty) edit back.

use serde_json::{Value, json};

use crate::Session;
use crate::draw::guard_hold::Guarded;
use crate::draw::move_lock::{Held, held_refusal};
use crate::draw::protect::{self, Lock, Passed, passed_words, refusal};
use crate::error::{EngineError, Result, failed};

/// Adds to the answer `out` the shapes a lock made the route pass over: their `ID`s under `locked`, and why under `says` (`done` is what was not done to them: "deleted").
/// Nothing is added when none was.
pub(in crate::cmd) fn note(passed: &[Passed], done: &str, out: &mut Value) {
    if passed.is_empty() {
        return;
    }
    if let Some(map) = out.as_object_mut() {
        map.insert("locked".to_owned(), json!(passed.iter().map(|p| p.id).collect::<Vec<u32>>()));
        if let Some(words) = passed_words(passed, done) {
            map.insert("says".to_owned(), Value::String(words));
        }
    }
}

/// [`note`] for a delete or a cut: where every shape listed stayed for its lock against deletion alone, the answer says `quiet`, and the window says nothing of them.
pub(in crate::cmd) fn note_deletion(passed: &[Passed], done: &str, out: &mut Value) {
    note(passed, done, out);
    if protect::kept_for_delete_lock(passed)
        && let Some(map) = out.as_object_mut()
    {
        map.insert("quiet".to_owned(), Value::Bool(true));
    }
}

/// Adds to the answer `out` of a delete or a cut the shapes to select after, under `selected` (`draw::protect::Deletable::select_after`). Nothing is added when there is none.
pub(in crate::cmd) fn note_selected(select: &[u32], out: &mut Value) {
    if select.is_empty() {
        return;
    }
    if let Some(map) = out.as_object_mut() {
        map.insert("selected".to_owned(), json!(select));
    }
}

/// Adds to the answer `out` the cells a `GUARD` kept from the change under `guarded`: each shape's `id` with its `cells`. No words go with
/// them, and the window says nothing.
pub(in crate::cmd) fn note_guarded(guarded: &Guarded, out: &mut Value) {
    if guarded.is_empty() {
        return;
    }
    if let Some(map) = out.as_object_mut() {
        let list: Vec<Value> = guarded.iter().map(|(id, cells)| json!({ "id": id, "cells": cells })).collect();
        map.insert("guarded".to_owned(), Value::Array(list));
    }
}

/// The refusal of the command `cmd` every shape of which a lock made it pass over, in the words of [`note`].
pub(in crate::cmd) fn refuse(cmd: &str, passed: &[Passed], done: &str) -> EngineError {
    refusal(passed, done).into_engine(cmd)
}

/// [`refuse`] when the command changed nothing and a lock passed a shape over.
pub(in crate::cmd) fn refused_whole(cmd: &str, changed: bool, passed: &[Passed], done: &str) -> Result<()> {
    if changed || passed.is_empty() { Ok(()) } else { Err(refuse(cmd, passed, done)) }
}

/// [`refused_whole`] for the shapes a move's locks held, in the words of [`held_refusal`].
pub(in crate::cmd) fn held_whole(cmd: &str, changed: bool, held: &[Held]) -> Result<()> {
    match held_refusal(held) {
        Some(words) if !changed => Err(failed(cmd, words)),
        _ => Ok(()),
    }
}

/// The words of a layout, a spacing or a move that a locked layer refused whole: the shapes `ids`, at most five named and the rest counted, and what was not `done` to them ("laid
/// out"). A layer is not cleared in the Protection dialog, so the words say what to unlock.
pub(in crate::cmd) fn shapes_on_locked_layer(ids: &[u32], done: &str) -> String {
    const NAMED: usize = 5;
    let named = ids.iter().take(NAMED).map(u32::to_string).collect::<Vec<_>>().join(", ");
    let more = ids.len().saturating_sub(NAMED);
    if ids.len() == 1 {
        format!(
            // i18n: done = laid out | spaced | turned | moved | lined up | lined up and spaced
            crate::said!("shape {ids} is on a locked layer, so nothing was {done}: unlock the layer first"),
            ids = &named,
            done = &done
        )
    } else if more == 0 {
        format!(
            // i18n: done = laid out | spaced | turned | moved | lined up | lined up and spaced
            crate::said!("shapes {ids} are on a locked layer, so nothing was {done}: unlock the layer first"),
            ids = &named,
            done = &done
        )
    } else {
        format!(
            // i18n: done = laid out | spaced | turned | moved | lined up | lined up and spaced
            crate::said!("shapes {ids} and {more} more are on a locked layer, so nothing was {done}: unlock the layer first"),
            ids = &named,
            more = &more,
            done = &done
        )
    }
}

/// The shapes `ids` named on `page` that `lock` leaves to the command `cmd`, and the ones it passes over (`draw::protect::split_own`); when every shape named is passed over, the
/// refusal in words (`done`: "formatted").
pub(in crate::cmd) fn free_of(s: &Session, page: u32, ids: &[u32], lock: Lock, cmd: &str, done: &str) -> Result<(Vec<u32>, Vec<Passed>)> {
    let doc = s.document_or(cmd)?;
    let (free, passed) = protect::split_own(doc, page, ids, lock).map_err(|problem| problem.into_engine(cmd))?;
    if free.is_empty() && !passed.is_empty() {
        return Err(refuse(cmd, &passed, done));
    }
    Ok((free, passed))
}

/// [`free_of`] for a format command: a shape with `LockFormat` is not formatted, a group with it neither (nor its members through it).
pub(in crate::cmd) fn formattable(s: &Session, page: u32, ids: &[u32], cmd: &str) -> Result<(Vec<u32>, Vec<Passed>)> {
    free_of(s, page, ids, Lock::Format, cmd, "formatted")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/shape/protect/tests.rs"]
mod tests;
