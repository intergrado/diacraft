//! The drawing in front gives way to another: a switch, a drawing added to the set and one taken out of it, and a parked one worked on for a moment.
//!
//! A switch is what the person sees. What is typed is sent to the drawing it was typed for, as a change of page sends it, and a drag under way is called off. It is no
//! undo step, moves no revision and changes nothing else in either drawing. **No drawing is switched while a dialog, a question, a file chooser or Presentation
//! Mode is up**, so that none of them is ever about a drawing that is not on view.

use std::path::Path;
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_i18n::tl;

use super::id::DrawingId;
use super::order::MOST_DRAWINGS;
use super::parked_drawing::ParkedDrawing;
use super::title::has_no_name;
use crate::app::DiacraftApp;
use crate::canvas::picture::Pictures;
use crate::files::save::job::save_under_way;
use crate::state::UiState;
use crate::window::drawing_views::DrawingViews;

impl DiacraftApp {
    /// Brings the open drawing `to` to the front, on its page with its zoom and its selection. Nothing happens when it is there already. The `Err` says in words why it
    /// stays behind.
    pub(crate) fn switch_drawing(&mut self, to: DrawingId) -> Result<(), String> {
        let Some(from) = self.drawings.front().filter(|_| self.drawings.order().contains(to)) else { return Err(not_open()) };
        if from == to && self.drawings.visited().is_none() {
            return Ok(());
        }
        self.leave_front()?;
        let Some(mut outgoing) = self.bring_in(from, to) else { return Err(not_open()) };
        outgoing.go_to_rest(self.drawings.next_stamp());
        self.drawings.park(from, outgoing);
        self.drawings.order_mut().bring_to_front(to);
        self.drawing_came_to_the_front();
        Ok(())
    }

    /// Whether one more drawing can be open. The `Err` says in words that the most are.
    pub(crate) fn room_for_another(&self) -> Result<(), String> {
        if self.drawings.order().len() < MOST_DRAWINGS {
            return Ok(());
        }
        // i18n: {n}: the most drawings that can be open at once.
        Err(tl!("{n} drawings are open. Close one to open another.").replace("{n}", &MOST_DRAWINGS.to_string()))
    }

    /// Opens a drawing beside the others: at the end of the row and in front. The `Err` says in words why it cannot be.
    pub(crate) fn add_drawing(&mut self, session: Session) -> Result<DrawingId, String> {
        self.room_for_another()?;
        self.leave_front()?;
        let front = self.drawings.front().ok_or_else(not_open)?;
        let id = self.park_new(session).ok_or_else(not_open)?;
        // The row takes a new drawing in front, and it is there only once its state is in the window's fields.
        self.drawings.order_mut().add(id);
        self.drawings.order_mut().bring_to_front(front);
        self.switch_drawing(id)?;
        // The View settings are the drawing's (`window_settings.rs`).
        self.showed_drawings_window_settings();
        Ok(id)
    }

    /// Takes the drawing `id` out of the set, with its changes, its stencils and the recovery copies of them all, or with its last version kept where somebody said to let it go: whoever calls has
    /// asked. When it was in front, the one that was in front before it comes back, and in the place of the only one stands a session with no document.
    pub(crate) fn remove_drawing(&mut self, id: DrawingId) -> Result<(), String> {
        if !self.drawings.order().contains(id) {
            return Err(not_open());
        }
        self.switch_verdict()?;
        if self.is_saving(id) {
            return Err(save_under_way());
        }
        self.in_drawing(id, DiacraftApp::let_the_drawing_go);
        if self.drawings.front() != Some(id) {
            let gone = self.drawings.take(id);
            self.drawings.order_mut().remove(id);
            self.let_files_go(gone);
            return Ok(());
        }
        if self.drawings.order().len() < 2 {
            let empty = self.park_new(Session::new()).ok_or_else(not_open)?;
            self.drawings.order_mut().add(empty);
        }
        self.keep_session_settings();
        if let Some(next) = self.drawings.order_mut().remove(id) {
            // What comes back is the drawing that is gone: its session, its pictures and its workers end here.
            let gone = self.bring_in(id, next);
            self.let_files_go(gone);
        }
        self.drawing_came_to_the_front();
        Ok(())
    }

    /// A browser keeps files for a drawing: the stencils it has open, and its own file, with the handle a save writes in place with. Those of the drawing that is gone are
    /// let go, but for what another open drawing uses.
    fn let_files_go(&self, gone: Option<ParkedDrawing>) {
        let Some(gone) = gone else { return };
        if let Some(path) = gone.session.drawing_path().filter(|path| !self.drawing_file_is_used(path))
            && let Some(host) = &self.hosting.host
        {
            host.forget_drawing(path);
        }
        for (_, path, _) in gone.ui.stencils.files {
            if !self.stencil_file_is_used(&path) {
                self.release_file(&path);
            }
        }
    }

    /// Whether the file at `path` is that of a drawing that is open.
    fn drawing_file_is_used(&self, path: &Path) -> bool {
        self.session.drawing_path() == Some(path) || self.drawings.uses_drawing_file(path)
    }

    /// Whether a drawing that is open has the stencil file at `path` open.
    pub(crate) fn stencil_file_is_used(&self, path: &Path) -> bool {
        self.ui.stencils.files.iter().any(|(_, file, _)| file == path) || self.drawings.uses_stencil_file(path)
    }

    /// Runs `f` with the drawing `id` in the window's fields and puts them back: for work on a drawing that does not come to the front. It sends no text, drops no picture,
    /// and leaves the order as it is. `None`, and `f` is not run, when no drawing has this id or another is visited already.
    ///
    /// The set remembers the visit: when `f` panics, whoever caught it ends it ([`DiacraftApp::end_visit`]).
    pub(crate) fn in_drawing<T>(&mut self, id: DrawingId, f: impl FnOnce(&mut DiacraftApp) -> T) -> Option<T> {
        if self.drawings.visited().is_some() {
            return None;
        }
        if self.drawings.front() == Some(id) {
            return Some(f(self));
        }
        self.swap_in_place(id)?;
        self.drawings.set_visited(Some(id));
        let made = f(self);
        self.end_visit();
        Some(made)
    }

    /// Puts the drawing in front back into the window's fields, when another was in them for a moment, and in a drawing its view in front. Nothing happens otherwise.
    pub(crate) fn end_visit(&mut self) {
        self.end_loan();
        let Some(id) = self.drawings.visited() else { return };
        self.drawings.set_visited(None);
        self.swap_in_place(id);
        // The choosers that are up are for the drawing in front.
        self.choosers_of_another_drawing();
    }

    /// Swaps the drawing in the window's fields with the one in the place of `id`, and leaves it there. `None` when nothing is in that place.
    fn swap_in_place(&mut self, id: DrawingId) -> Option<()> {
        let mut parked = self.drawings.take(id)?;
        parked.swap_with(self);
        self.drawings.park(id, parked);
        Some(())
    }

    /// Why no other drawing can come to the front now, in words.
    pub(crate) fn switch_verdict(&self) -> Result<(), String> {
        // The words of a save that the browser has not finished name what it saves.
        if let Some(words) = self.browser_is_saving() {
            return Err(words);
        }
        let busy = self.modal_besides_a_save()
            || self.a_save_closes_the_window()
            || self.file_dialog().is_some()
            || self.saving.after.is_some()
            || self.presenting()
            || self.drawings.visited().is_some();
        if busy { Err(tl!("Finish or close what is open first.").to_owned()) } else { Ok(()) }
    }

    /// Makes the drawing in front ready to go to the back: what is typed is sent, a drag is called off, and what a command changed of the person's settings is kept.
    fn leave_front(&mut self) -> Result<(), String> {
        self.switch_verdict()?;
        self.finish_typing(self.board.context().as_ref());
        self.settle_step_selection();
        self.ui.edit.call_off_drag();
        self.end_row_drag();
        self.keep_session_settings();
        // What was typed may have raised a question of its own.
        self.switch_verdict()
    }

    /// Sends what is typed to the drawing it was typed for: the boxes of the panes and of the tabs, as a click away from each leaves it, then the text on the page.
    pub(crate) fn finish_typing(&mut self, ctx: Option<&egui::Context>) {
        if let Some(ctx) = ctx {
            self.finish_pane_edits_for_open(ctx);
            self.finish_explorer_name(ctx);
        }
        self.finish_data_set_name();
        self.finish_data_set_rename();
        self.finish_table_cell();
        self.write_ticking();
        self.end_page_tab_work();
        self.commit_pending_text();
    }

    /// Puts the parked drawing `to` in the window's fields and gives it what is the person's and not a drawing's. → the drawing `from`, which was there.
    fn bring_in(&mut self, from: DrawingId, to: DrawingId) -> Option<ParkedDrawing> {
        let mut parked = self.drawings.take(to)?;
        // The simulation view is of the drawing in front, and ends with it.
        self.close_simulation();
        parked.swap_with(self);
        self.give_what_is_the_persons(&parked.session);
        // A copy that cannot leave the drawing it was made in is said once.
        if let Err(why) = self.session.take_copy_from(&parked.session)
            && self.drawings.is_new_refusal(from, parked.session.copy_serial())
        {
            self.say_failure(&why);
        }
        Some(parked)
    }

    /// The drawing in the window's fields is another than in the last frame: what the window kept of the last one is let go, and this one is read as it is now.
    fn drawing_came_to_the_front(&mut self) {
        self.choosers_of_another_drawing();
        self.clear_drawing_notice();
        self.trim_hidden_images();
        self.ui.print.began_another_drawing();
        self.ui.theme_preview.end();
        self.ui.stencils.forget_list();
        self.stencil_list();
        // The drawing may have changed while it was hidden: a page that is gone gives way to the first page, and the selection keeps what is still there.
        if let Some(page) = self.current_page() {
            self.ensure_scene(page);
        }
    }

    /// Parks a drawing that was never in front, with the numbers of its own that the window gives. It is not in the row yet. → its id, or `None` once every number has been given.
    fn park_new(&mut self, session: Session) -> Option<DrawingId> {
        let (id, view) = (self.drawings.next_id()?, self.drawings.next_view()?);
        let source = self.ui.drawing_views.source();
        let ui = UiState {
            generation: self.drawings.next_generation(),
            pictures: Pictures::from_source(Arc::clone(&source)),
            drawing_views: DrawingViews::with_first(view, source),
            // Every drawing has the same room, so that its zoom is known before it is drawn.
            canvas_rect: self.ui.canvas_rect,
            ..UiState::default()
        };
        let number = if has_no_name(&session) { self.drawings.next_number() } else { 0 };
        self.drawings.park(id, ParkedDrawing::new(session, ui, number));
        Some(id)
    }
}

/// What is said of a drawing that is not in the set.
fn not_open() -> String {
    tl!("That drawing is not open.").to_owned()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/switch/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/switch/seams.rs"]
mod seams;
