//! The window of a master that opens again when its Update is undone, with the changes in it, and closes again when the Update is redone.

use std::sync::Arc;

use super::caches::Caches;
use super::{DocId, DocKind, MAX_MASTER_WINDOWS, SideKind, SideSpec};
use crate::error::Result;
use crate::history::ClosedWindow;
use crate::session::{Session, State};

/// What became of the window of a master whose Update was undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reopened {
    /// It is open with the changes in it, and is the active document.
    Open(DocId),
    /// The master was open in a window with other changes. That one keeps them and is the active document.
    KeptOthers(DocId),
    /// As many master windows are open as may be.
    NoRoom,
    /// The master is not there.
    NoMaster,
}

impl Session {
    /// How many steps were ever made in the drawing's history, whichever document is active.
    pub(crate) fn drawing_steps_made(&self) -> u64 {
        self.steps_made(&DocId::Drawing)
    }

    /// Closes the master window `id` after its Update. When the Update made a step of the drawing since [`Session::drawing_steps_made`] was `made`, the step keeps the window for its Undo.
    pub(crate) fn close_into_step(&mut self, cmd: &str, id: &DocId, made: u64) -> Result<()> {
        let (info, state) = self.take_out(cmd, id)?;
        let step = self.drawing_steps_made();
        let (Some(owner), Some(master), true) = (info.owner, info.master, step > made) else { return Ok(()) };
        let page = self.document_of(&owner).map_or(0, |doc| crate::odgfile::hold::unshared_bytes(&state.doc, &doc));
        let bytes = page.saturating_add(state.history.total_bytes());
        let window = ClosedWindow { owner, master, mark: info.mark, title: info.title, state, bytes, _memory: self.budget.hold(bytes) };
        if let Some(drawing) = self.side.state_mut(&DocId::Drawing, &mut self.state) {
            drawing.history.keep_window(step, Arc::new(window));
            let cut = drawing.history.take_cut();
            Session::credit_history_cut(drawing, None, &None, cut, false);
        }
        self.settle_stencil_marks();
        self.publish_held();
        Ok(())
    }

    /// The window kept with the step that an undo of the active document took back last.
    pub(crate) fn undone_window(&self) -> Option<Arc<ClosedWindow>> {
        self.state.as_ref()?.history.window_undone().cloned()
    }

    /// Opens `window` again, with its page as it was when the Update closed it and its own steps, and makes it the active document. A window of the master that is open and has no change
    /// takes the page and the steps in place of its own.
    pub(crate) fn reopen(&mut self, cmd: &str, window: &ClosedWindow) -> Result<Reopened> {
        let there = self.document_of(&window.owner).is_some_and(|doc| doc.master(window.master).is_some_and(|master| master.mark.same(&window.mark)));
        if !there {
            return Ok(Reopened::NoMaster);
        }
        if let Some(open) = self.master_window_of(&window.owner, window.master, &window.mark) {
            let changed = self.state_of(&open).is_some_and(State::is_unsaved);
            if !changed {
                // The caches that are made here hold on this session's budget.
                let _budget = self.budget.enter();
                self.side.park(&open, window.state.clone(), Caches::fresh());
            }
            self.activate(cmd, &open)?;
            return Ok(if changed { Reopened::KeptOthers(open) } else { Reopened::Open(open) });
        }
        if self.side.count(DocKind::Master) >= MAX_MASTER_WINDOWS {
            return Ok(Reopened::NoRoom);
        }
        let kind = SideKind::Master { owner: window.owner.clone(), master: window.master, mark: window.mark.clone() };
        let id = self.add_side(cmd, SideSpec { kind, title: window.title.clone(), state: window.state.clone() })?;
        self.activate(cmd, &id)?;
        Ok(Reopened::Open(id))
    }

    /// Closes the window that the Undo of the step just redone had opened, when nothing was changed in it since. One with a change stays, with what it holds.
    pub(in crate::session) fn close_redone_window(&mut self, cmd: &str) -> Result<()> {
        let Some(window) = self.state.as_ref().and_then(|state| state.history.window_redone().cloned()) else { return Ok(()) };
        let Some(open) = self.master_window_of(&window.owner, window.master, &window.mark) else { return Ok(()) };
        if self.state_of(&open).is_some_and(|state| window.is_as_closed(state)) {
            self.take_out(cmd, &open)?;
        }
        Ok(())
    }
}
