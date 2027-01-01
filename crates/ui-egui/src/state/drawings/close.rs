//! Closing a drawing with all its windows, or the window of one of its masters, as a person does it.
//!
//! A drawing with changes that are not saved is asked about first, on view, and so is the window of a master. After the last drawing the program stays open, with no drawing, on the File view's Home page.
//! What a program sends is `close_command.rs`.

use std::collections::VecDeque;

use egui::Context;
use serde_json::json;

use super::id::DrawingId;
use super::parked_drawing::ParkedDrawing;
use super::tab::{Close, Tab, close_step};
use crate::app::DiacraftApp;
use crate::files::save::Then;
use crate::state::BackstagePage;
use crate::window::drawing_views::{DrawingViews, ViewDocument, ViewId};

/// What Close Others has yet to do. It waits while the question of the close `waiting` is up.
pub(crate) struct CloseOthers {
    /// The window whose tab stays.
    keep: ViewId,
    waiting: Then,
    /// The closes after `waiting`, in the order of the row.
    rest: VecDeque<Then>,
}

impl DiacraftApp {
    /// Why the drawing in front cannot be closed, or `Ok`: there is none.
    pub(crate) fn close_drawing_verdict(&self) -> Result<(), String> {
        if self.session.drawing_document().is_some() { Ok(()) } else { Err("no document open".to_owned()) }
    }

    /// File > Close: the drawing in front closes with all its windows, after the question about what is not saved.
    pub(crate) fn close_front_drawing(&mut self, ctx: &Context) {
        if self.close_drawing_verdict().is_ok()
            && let Some(front) = self.drawings.front()
        {
            self.ask_then(ctx, Then::CloseDrawing(front));
        }
    }

    /// Close Window: the window in front closes, and with the last window of its drawing the drawing.
    pub(crate) fn close_front_window(&mut self, ctx: &Context) {
        self.close_window_of_person(ctx, self.ui.drawing_views.active());
    }

    /// The person closes the window `view`, of whichever drawing: by the cross of its tab, a key or a Close Window row. The last window of a drawing closes the drawing, after its question. The
    /// window of a master asks whether to update the master, where it has changes.
    pub(crate) fn close_window_of_person(&mut self, ctx: &Context, view: ViewId) {
        if let Some(words) = self.browser_is_saving() {
            self.set_notice(&diacraft_i18n::reason(&words));
            return;
        }
        let Some(tab) = self.all_tabs().into_iter().find(|tab| tab.view == view) else { return };
        let (drawing, document) = (tab.drawing, self.document_of_tab(tab));
        if document.is_master() {
            self.ask_then(ctx, Then::CloseMaster(drawing, document));
            return;
        }
        match close_step(self.windows_of_drawing(drawing)) {
            Close::Window => self.close_window_alone(drawing, view),
            Close::Drawing if self.drawings.front() == Some(drawing) => self.close_front_drawing(ctx),
            Close::Drawing => self.ask_then(ctx, Then::CloseDrawing(drawing)),
        }
    }

    /// Closes the window `view` of `drawing`, which has others: nothing is lost.
    fn close_window_alone(&mut self, drawing: DrawingId, view: ViewId) {
        let closed = self.in_drawing(drawing, |app| app.execute("window.closeView", &json!({"view": view})));
        if let Some(Err(error)) = closed {
            self.say_failure(&error);
        }
    }

    /// Close Others: every tab but that of the window `view` closes. The other windows of its drawing go first, with nothing to ask, then the windows of its masters and the other drawings in
    /// the order of the row, one after another, each after its question. Cancel stops there. A master is open in its drawing, so a drawing keeps its last window when the tab that stays is
    /// that of a master.
    pub(crate) fn close_other_tabs(&mut self, ctx: &Context, view: ViewId) {
        let Some(kept) = self.all_tabs().into_iter().find(|tab| tab.view == view) else { return };
        let drawing = kept.drawing;
        let (masters, windows): (Vec<Tab>, Vec<Tab>) =
            self.all_tabs().into_iter().filter(|tab| tab.drawing == drawing && *tab != kept).partition(|tab| self.document_of_tab(*tab).is_master());
        for window in windows {
            if self.windows_of_drawing(drawing) > 1 {
                self.close_window_alone(drawing, window.view);
            }
        }
        let masters = masters.into_iter().map(|tab| Then::CloseMaster(drawing, self.document_of_tab(tab)));
        let drawings = self.drawings.order().ids().iter().copied().filter(|id| *id != drawing).map(Then::CloseDrawing);
        let rest = masters.chain(drawings).collect();
        self.close_next_of(ctx, view, rest);
    }

    /// Does the closes of `rest` until one has a question to be answered, or none is left and the window `keep` comes to the front.
    fn close_next_of(&mut self, ctx: &Context, keep: ViewId, mut rest: VecDeque<Then>) {
        while let Some(next) = rest.pop_front() {
            self.ask_then(ctx, next.clone());
            // Still open: a question is up, or it cannot close now. A later request lets the rest go (`ask_then`).
            if self.is_yet_to_close(&next) {
                self.drawings.close_others = Some(CloseOthers { keep, waiting: next, rest });
                return;
            }
        }
        self.show_view_of_row(keep);
    }

    /// Whether what `then` closes is open still.
    fn is_yet_to_close(&self, then: &Then) -> bool {
        match then {
            Then::CloseMaster(drawing, master) => self.views_of_drawing(*drawing).is_some_and(|views| views.window_of(*master).is_some()),
            Then::CloseDrawing(id) => self.drawings.order().contains(*id),
            _ => false,
        }
    }

    /// The close `then` of a drawing, or of the window of a master, that a person asked for has had its answers: it is done, and a Close Others that waited for this one goes on.
    pub(crate) fn close_answered_tab(&mut self, ctx: &Context, then: &Then) {
        match then {
            Then::CloseMaster(drawing, master) => self.close_window_of_master(*drawing, *master),
            Then::CloseDrawing(id) => self.close_drawing_of_person(*id),
            _ => {}
        }
        if let Some(others) = self.drawings.close_others.take_if(|others| others.waiting == *then) {
            self.close_next_of(ctx, others.keep, others.rest);
        }
    }

    /// Closes the window of `master` without its changes, which the person has answered for by now. Nothing happens once it is closed: Yes, which updates the master, closes it too.
    fn close_window_of_master(&mut self, drawing: DrawingId, master: ViewDocument) {
        let closed = self.in_drawing(drawing, |app| {
            app.ui.drawing_views.window_of(master)?;
            app.execute("master.close", &json!({"document": master.to_string(), "update": false})).err()
        });
        if let Some(why) = closed.flatten() {
            self.say_failure(&why);
        }
    }

    /// The windows of the open drawing `id`.
    fn views_of_drawing(&self, id: DrawingId) -> Option<&DrawingViews> {
        if self.drawings.held() == Some(id) { Some(&self.ui.drawing_views) } else { self.drawings.parked(id).map(ParkedDrawing::views) }
    }

    /// The document that the window of `tab` shows.
    pub(crate) fn document_of_tab(&self, tab: Tab) -> ViewDocument {
        self.views_of_drawing(tab.drawing).map_or(ViewDocument::Drawing, |views| views.document_of(tab.view))
    }

    /// How many windows of its own the drawing `id` has: those of its masters are not among them.
    pub(crate) fn windows_of_drawing(&self, id: DrawingId) -> usize {
        self.views_of_drawing(id).map_or(0, DrawingViews::count)
    }

    /// Closes the drawing `id`, whose changes the person has answered for by now. The File view it was closed from gives way to the drawing that comes back.
    fn close_drawing_of_person(&mut self, id: DrawingId) {
        match self.close_drawing(id) {
            Ok(()) if self.session.drawing_document().is_some() => self.ui.backstage = None,
            Ok(()) => {}
            Err(why) => self.set_notice(&why),
        }
    }

    /// Closes the drawing `id` with its windows and its changes: whoever calls has asked. After the last one the File view shows Home. The `Err` says in words why it stays.
    pub(super) fn close_drawing(&mut self, id: DrawingId) -> Result<(), String> {
        self.remove_drawing(id)?;
        if self.session.drawing_document().is_none() {
            self.ui.new_page.close_detail();
            self.ui.backstage = Some(BackstagePage::Home);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/close/tests.rs"]
mod tests;
