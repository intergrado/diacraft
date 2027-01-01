//! Making a view active, opening and closing views, and stepping through them.
//!
//! Making a view active sends the text box that is open, calls off a drag under way, swaps the view's state with the window's, lets the page that is gone give
//! way to the first page, prunes the selection against the drawing as it is, and brings the view to the front. It is no undo step, moves no revision and changes nothing in the
//! drawing.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

use super::documents::{CLOSED_BY_ITS_OWN, ONE_WINDOW};
use super::{DrawingViews, ParkedView, ViewId, no_such_view, too_many};
use crate::app::DiacraftApp;
use crate::edit::typing::reopen::hand_over_closed_editors;
use crate::state::drawings::{Tab, step};

impl DiacraftApp {
    /// Runs one of the commands of the views (`window.newView`, `window.showView`, `window.nextView`, `window.previousView`, `window.closeView`).
    pub(crate) fn run_view_command(&mut self, id: &str, params: &Map<String, Value>) -> Result<()> {
        // While the browser takes a file no tab switches and none closes: each of these does one or the other.
        if let Some(words) = self.browser_is_saving() {
            return Err(refused(id, words));
        }
        self.change_windows(id, params)?;
        // The windows that stand together have their places again: one came, went or came to the front.
        if self.drawings.tiles.is_on() {
            self.give_areas();
        }
        Ok(())
    }

    fn change_windows(&mut self, id: &str, params: &Map<String, Value>) -> Result<()> {
        match id {
            "window.newView" => self.open_view(),
            "window.showView" => {
                let named = view_param(id, params, true)?.unwrap_or_default();
                let tab = self.all_tabs().into_iter().find(|tab| u64::from(tab.view) == named);
                self.show_tab(id, tab.ok_or_else(|| EngineError::BadParams { cmd: id.to_owned(), msg: no_such_view(named) })?)
            }
            "window.nextView" => self.step_view(id, true),
            "window.previousView" => self.step_view(id, false),
            _ => {
                let named = view_param(id, params, false)?;
                let view = match named {
                    Some(named) => {
                        known(&self.ui.drawing_views, named).ok_or_else(|| EngineError::BadParams { cmd: id.to_owned(), msg: no_such_view(named) })?
                    }
                    None => self.ui.drawing_views.active(),
                };
                if self.ui.drawing_views.document_of(view).is_master() {
                    return Err(refused(id, CLOSED_BY_ITS_OWN.to_owned()));
                }
                self.close_view(view)
            }
        }
    }

    /// New Window: a view of the drawing on the page on view, in front. From the window of a group it is a window of the group's page (`group_view/settle.rs`).
    fn open_view(&mut self) -> Result<()> {
        if self.ui.drawing_views.shows_a_master() {
            return Err(refused("window.newView", ONE_WINDOW.to_owned()));
        }
        if self.ui.drawing_views.shown_group().is_some() {
            let view = self.add_window_of_the_page().ok_or_else(|| refused("window.newView", too_many()))?;
            self.make_active(view);
            return Ok(());
        }
        let parked = ParkedView::opened_like(&self.ui, &self.ui.drawing_views.source);
        let Some(view) = self.ui.drawing_views.add(parked, || self.drawings.next_view()) else { return Err(refused("window.newView", too_many())) };
        self.make_active(view);
        Ok(())
    }

    /// Next Window and Previous Window: the view after or before the one in front, in the order of the row of tabs: the drawings as they were opened, the views of one together.
    fn step_view(&mut self, cmd: &str, forward: bool) -> Result<()> {
        let tabs = self.all_tabs();
        let active = self.ui.drawing_views.active();
        let next = tabs.iter().find(|tab| tab.view == active).and_then(|at| step(&tabs, *at, forward));
        next.map_or(Ok(()), |tab| self.show_tab(cmd, tab))
    }

    /// Brings the window `tab` to the front: its drawing first, when another is in front, and then the view.
    fn show_tab(&mut self, cmd: &str, tab: Tab) -> Result<()> {
        if self.drawings.held() != Some(tab.drawing) {
            self.switch_drawing(tab.drawing).map_err(|why| refused(cmd, why))?;
        }
        self.bring_to_front(tab.view).map_err(|why| refused(cmd, why))
    }

    /// Closes the view `id` and nothing else: the drawing stays open, and the view that was in front before comes to the front when `id` was in front.
    fn close_view(&mut self, id: ViewId) -> Result<()> {
        if self.ui.drawing_views.count() < 2 {
            return Err(refused("window.closeView", super::ONLY_VIEW.to_owned()));
        }
        if id == self.ui.drawing_views.active()
            && let Some(next) = self.ui.drawing_views.behind()
        {
            self.make_active(next);
        }
        // The view's state, its picture's worker and its reader of pages go with its entry.
        self.ui.drawing_views.remove(id);
        Ok(())
    }

    /// [`DiacraftApp::bring_to_front`] for a view of the document on view, which nothing holds back.
    pub(super) fn make_active(&mut self, id: ViewId) {
        if let Err(why) = self.bring_to_front(id) {
            self.set_notice(&why);
        }
    }

    /// Brings the view `id` to the front, with the document that it shows. Nothing happens when it is in front already or is not there. The `Err` says in words why it stays behind.
    pub(crate) fn bring_to_front(&mut self, id: ViewId) -> std::result::Result<(), String> {
        let outgoing = self.ui.drawing_views.active();
        if id == outgoing || !self.ui.drawing_views.contains(id) {
            return Ok(());
        }
        // The text box that is open is sent, as a change of page sends it, while the document it was typed in is the active one.
        self.commit_pending_text();
        self.activate_document_of(id)?;
        self.show_in_front(outgoing, id);
        Ok(())
    }

    /// Brings the view `incoming`, whose document is the active one, to the front in place of `outgoing`.
    pub(super) fn show_in_front(&mut self, outgoing: ViewId, incoming: ViewId) {
        // A drag under way is called off, as Escape calls it off.
        self.ui.edit.call_off_drag();
        self.follow_the_document(outgoing, incoming);
        // The shape walk's focus is of the view that goes to the back, and ends with it (`edit/keyboard/shape_focus.rs`).
        self.ui.edit.focus_walk.end();
        self.swap_views(outgoing, incoming);
        // A page that is gone gives way to the first page, and what is selected is pruned against the drawing as it is, before the ribbon is drawn.
        if let Some(page) = self.current_page() {
            self.ensure_scene(page);
        }
    }

    /// Parks the view in front as `outgoing` and puts the parked view `incoming` in the window's fields, at the front.
    fn swap_views(&mut self, outgoing: ViewId, incoming: ViewId) {
        let views = &mut self.ui.drawing_views;
        let Some(mut parked) = views.entries.iter_mut().find(|e| e.id == incoming).and_then(|e| e.parked.take()) else { return };
        // What belongs to the window and not to one view goes with the front, and so do the editors that the steps of the drawing closed.
        self.ui.edit.hand_over(&mut parked.edit);
        hand_over_closed_editors(&mut self.ui.edit, &mut parked.edit);
        parked.swap_with(&mut self.ui);
        // The view that went to the back is not shown: it gives up its worker and keeps its last image.
        parked.pictures.rest();
        let stamp = self.drawings.next_stamp();
        let views = &mut self.ui.drawing_views;
        if let Some(entry) = views.entries.iter_mut().find(|e| e.id == outgoing) {
            entry.parked = Some(parked);
            entry.hidden_at = stamp;
        }
        views.stack.retain(|s| *s != incoming);
        views.stack.push(incoming);
        self.trim_hidden_images();
    }
}

/// The view that follows (`forward`) or precedes the view at `at` among `count`, wrapping round the ends. Always a place among `count` where there is one.
pub(crate) fn ring_step(count: usize, at: usize, forward: bool) -> usize {
    let last = count.saturating_sub(1);
    if forward {
        if at >= last { 0 } else { at + 1 }
    } else if at == 0 || at > last {
        last
    } else {
        at - 1
    }
}

/// A refusal of the command `cmd` with the words of the window's limits.
fn refused(cmd: &str, reason: String) -> EngineError {
    EngineError::Disabled { cmd: cmd.to_owned(), reason }
}

/// The view a command names under `view`: `None` when it is left out and `required` is not set.
fn view_param(cmd: &str, params: &Map<String, Value>, required: bool) -> Result<Option<u64>> {
    match params.get("view") {
        None | Some(Value::Null) if !required => Ok(None),
        None | Some(Value::Null) => Err(EngineError::BadParams { cmd: cmd.to_owned(), msg: "missing `view`".to_owned() }),
        Some(value) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| EngineError::BadParams { cmd: cmd.to_owned(), msg: "`view` must be a whole number: an id of `views`".to_owned() }),
    }
}

/// The view an id names, if the window has it.
fn known(views: &DrawingViews, id: u64) -> Option<ViewId> {
    ViewId::try_from(id).ok().filter(|id| views.contains(*id))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/switch/tests.rs"]
mod tests;
