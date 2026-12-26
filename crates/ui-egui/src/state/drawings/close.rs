//! Closing a drawing with all its windows, as a person does it.
//!
//! A drawing with changes that are not saved is asked about first, on view. After the last drawing the program stays open, with no drawing, on the File view's Home page.
//! What a program sends is `close_command.rs`.

use std::collections::VecDeque;

use egui::Context;
use serde_json::json;

use super::id::DrawingId;
use super::tab::{Close, close_step};
use crate::app::DiacraftApp;
use crate::files::save::Then;
use crate::state::BackstagePage;
use crate::window::drawing_views::ViewId;

/// What Close Others has yet to do. It waits while the drawing `waiting` is asked about.
pub(crate) struct CloseOthers {
    /// The window whose tab stays.
    keep: ViewId,
    waiting: DrawingId,
    /// The drawings after `waiting`, in the order of the row.
    rest: VecDeque<DrawingId>,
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

    /// The person closes the window `view`, of whichever drawing: by the cross of its tab, a key or a Close Window row. The last window of a drawing closes the drawing, after its question.
    pub(crate) fn close_window_of_person(&mut self, ctx: &Context, view: ViewId) {
        if let Some(words) = self.browser_is_saving() {
            self.set_notice(&diacraft_i18n::reason(&words));
            return;
        }
        let tabs = self.all_tabs();
        let Some(drawing) = tabs.iter().find(|tab| tab.view == view).map(|tab| tab.drawing) else { return };
        match close_step(tabs.iter().filter(|tab| tab.drawing == drawing).count()) {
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

    /// Close Others: every tab but that of the window `view` closes. The other windows of its drawing go first, with nothing to ask, then the other drawings in the order
    /// of the row, one after another, each after its question. Cancel stops there.
    pub(crate) fn close_other_tabs(&mut self, ctx: &Context, view: ViewId) {
        let tabs = self.all_tabs();
        let Some(drawing) = tabs.iter().find(|tab| tab.view == view).map(|tab| tab.drawing) else { return };
        for other in tabs.iter().filter(|tab| tab.drawing == drawing && tab.view != view) {
            self.close_window_alone(drawing, other.view);
        }
        let rest = self.drawings.order().ids().iter().copied().filter(|id| *id != drawing).collect();
        self.close_next_of(ctx, view, rest);
    }

    /// Closes the drawings of `rest` until one has a question to be answered, or none is left and the window `keep` comes to the front.
    fn close_next_of(&mut self, ctx: &Context, keep: ViewId, mut rest: VecDeque<DrawingId>) {
        while let Some(next) = rest.pop_front() {
            self.ask_then(ctx, Then::CloseDrawing(next));
            // Still open: a question is up, or it cannot close now. A later request lets the rest go (`ask_then`).
            if self.drawings.order().contains(next) {
                self.drawings.close_others = Some(CloseOthers { keep, waiting: next, rest });
                return;
            }
        }
        self.show_view_of_row(keep);
    }

    /// A close of the drawing `id` that a person asked for has had its answers: it closes, and a Close Others that waited for this one goes on.
    pub(crate) fn close_answered_drawing(&mut self, ctx: &Context, id: DrawingId) {
        self.close_drawing_of_person(id);
        if let Some(others) = self.drawings.close_others.take_if(|others| others.waiting == id) {
            self.close_next_of(ctx, others.keep, others.rest);
        }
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
