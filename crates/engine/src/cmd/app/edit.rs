//! Undo and redo, and the names of the steps they take.

use std::collections::HashSet;

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::cmd::params::{optional_bool, optional_whole};
use crate::cmd::{CommandSpec, can_redo, can_undo, has_document, masters};
use crate::error::bad;
use crate::history::Selected;
use crate::session::Reopened;
use crate::session::side::MAX_MASTER_WINDOWS;
use crate::{Result, Session, draw};

const UNDO_PARAMS: &str = "steps: whole number from 1, optional (default 1). The steps taken back, newest first, each as one Undo takes it. \
                           A number larger than the history holds is refused, with nothing changed; window: true or false, optional (default false). \
                           With true an Undo whose last step is Master Changes opens the master's window again, with the changes in it and its own steps, and makes it the active document. \
                           The answer's master_window says which master it is, and whether its window was opened";

const REDO_PARAMS: &str = "steps: whole number from 1, optional (default 1). The steps put again, the next one first, each as one Redo puts it. \
                           A number larger than the history holds is refused, with nothing changed";

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("edit.undo", "Undo", ["Edit"], Some("Cmd+Z"), UNDO_PARAMS, can_undo, undo),
        cmd!("edit.redo", "Redo", ["Edit"], Some("Cmd+Shift+Z"), REDO_PARAMS, can_redo, redo),
        cmd!(query "edit.history", "Show Undo Steps", ["Edit"], None, "none", has_document, history),
    ]
}

/// Takes back the newest step, or the newest `steps` of them → `{label}`, the name of the last step taken, and `{label, selected, page}` when that step keeps what was selected before
/// it ([`step`]). A step of a stencil open for editing is taken back in the stencil, and the drawing and what is selected in it stay as they are. For Master Changes the answer has
/// `master_window` too ([`window_of_undone`]).
fn undo(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.undo";
    let open = optional_bool(p, "window", ID)?.unwrap_or(false);
    let mut out = step(s, ID, true, p)?;
    if let Some(window) = window_of_undone(s, ID, open)? {
        out["master_window"] = window;
    }
    Ok(out)
}

/// Puts again the step undo took back, or `steps` of them → `{label}`, and `{label, selected, page}` when the last step put keeps what was selected just after it ([`step`]).
fn redo(s: &mut Session, p: &Value) -> Result<Value> {
    step(s, "edit.redo", false, p)
}

/// What is said of the master window whose Update the last step taken back was → `{owner, master, reopened}`, and nothing for any other step. The window is opened again when `open` asks for it,
/// and then `document` is the window that is active now. `says` is why it is not the one that was closed.
fn window_of_undone(s: &mut Session, cmd: &str, open: bool) -> Result<Option<Value>> {
    let Some(window) = s.undone_window() else { return Ok(None) };
    let mut out = json!({ "owner": window.owner.to_string(), "master": window.master, "reopened": false });
    if !open {
        return Ok(Some(out));
    }
    let name = s.document_of(&window.owner).and_then(|doc| doc.master(window.master).map(|master| masters::named(master))).unwrap_or_default();
    match s.reopen(cmd, &window)? {
        Reopened::Open(id) => {
            out["reopened"] = json!(true);
            out["document"] = json!(id.to_string());
        }
        Reopened::KeptOthers(id) => {
            out["document"] = json!(id.to_string());
            out["says"] = json!(format!(
                crate::said!("The window of {name} has other changes. Redo in the drawing brings back the ones that were undone."),
                name = &name
            ));
        }
        Reopened::NoRoom => {
            out["says"] = json!(format!(
                crate::said!("The window of {name} was not opened. At most {most} master windows are open at once: close one first."),
                name = &name,
                most = &MAX_MASTER_WINDOWS
            ));
        }
        Reopened::NoMaster => {}
    }
    Ok(Some(out))
}

/// The names of the steps → `{undo, redo}`, the next one first in each. A history holds a bounded number of steps, so the answer is bounded.
fn history(s: &mut Session, _: &Value) -> Result<Value> {
    let (undo, redo) = s.history().map_or_else(Default::default, |h| (h.undo_labels().collect::<Vec<_>>(), h.redo_labels().collect::<Vec<_>>()));
    Ok(json!({ "undo": undo, "redo": redo }))
}

/// Takes back (`undo`) or puts again one step, or as many as `steps` says, for the command `cmd` → the name of the last, and what that step keeps for a frontend to select:
/// `page`, the page that was on view, and `selected`, the shapes of it that were selected and are on it now, in their order. An empty `selected` says that nothing was. A step that
/// keeps nothing answers its name alone. With `steps` given the answer has `steps` too, the number taken.
fn step(s: &mut Session, cmd: &str, undo: bool, p: &Value) -> Result<Value> {
    let asked = optional_whole(p, "steps", cmd)?;
    let steps = asked.unwrap_or(1);
    check_steps(s, cmd, undo, steps)?;
    // After the check above nothing in the loop can fail but a batch (an undo group), which `step_history` refuses at the first call. An error from a later call would be returned, and the
    // command then changes nothing.
    let (mut label, mut selected) = s.step_history(cmd, undo)?;
    for _ in 1..steps {
        (label, selected) = s.step_history(cmd, undo)?;
    }
    let mut out = json!({ "label": &*label });
    // Only the last step's selection is worked out: `on_page_again` walks a page.
    if let Some(selected) = selected {
        out["selected"] = json!(s.document().map_or_else(Vec::new, |doc| on_page_again(doc, &selected)));
        out["page"] = json!(selected.page);
    }
    if asked.is_some() {
        out["steps"] = json!(steps);
    }
    Ok(out)
}

/// Refuses no step, and more steps than the history holds in the direction asked, before any is taken.
fn check_steps(s: &Session, cmd: &str, undo: bool, steps: u32) -> Result<()> {
    if steps == 0 {
        return Err(bad(cmd, "`steps` must be 1 or more"));
    }
    let held = s.history().map_or(0, |h| if undo { h.undo_len() } else { h.redo_len() });
    if usize::try_from(steps).unwrap_or(usize::MAX) <= held {
        return Ok(());
    }
    Err(bad(cmd, past_history_words(held, undo, steps)))
}

/// The words that refuse more steps than the `held` ones of the history in the direction asked.
fn past_history_words(held: usize, undo: bool, steps: u32) -> String {
    if undo {
        crate::counted!(
            held,
            "the history holds {n} step to undo, fewer than the {steps} asked for",
            "the history holds {n} steps to undo, fewer than the {steps} asked for",
            steps = &steps
        )
    } else {
        crate::counted!(
            held,
            "the history holds {n} step to redo, fewer than the {steps} asked for",
            "the history holds {n} steps to redo, fewer than the {steps} asked for",
            steps = &steps
        )
    }
}

/// The `ID`s of `selected` that a shape of its page has, at any depth, in their order: one walk of the page for all of them. A page that cannot be walked has none.
fn on_page_again(doc: &Document, selected: &Selected) -> Vec<u32> {
    let wanted: HashSet<u32> = selected.ids.iter().copied().collect();
    let found = draw::find_named(doc, selected.page, &wanted).unwrap_or_default();
    selected.ids.iter().copied().filter(|id| found.contains_key(id)).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/app/edit/tests.rs"]
mod tests;
