//! A close while a save, an export, a report or a print is being made: the window waits for the file or the print and then closes. A second close asks whether to close without it, but for a save,
//! which nothing cuts short.

use diacraft_i18n::tl;
use egui::{Context, ViewportCommand};

use super::Then;
use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::state::drawings::DrawingId;
use crate::window::notice::Work;
use crate::window::theme::Tokens;

/// A close that waits for the file being written or the print being made.
#[derive(Debug)]
pub(crate) struct CloseWait {
    /// The file's name, or the PDF's file or the drawing of a print.
    name: String,
    /// The revision of each open drawing when the wait began: an edit made meanwhile is asked about again.
    revisions: Vec<(DrawingId, u64)>,
    /// The close of a program's `app.quit` has come: nobody is asked.
    program: bool,
    /// The question whether to close without the file or print is on the screen.
    asking: bool,
    /// A print is under way: the words that wait and ask say printed, not written.
    printing: bool,
}

impl DiacraftApp {
    /// Asks before the window closes with unsaved changes, in the drawing in front or in one behind, and holds the close back while an export, a report or a print is being made. A close a program asked for
    /// (`app.quit`) is not asked about, but what is being typed is sent first all the same. It runs once a frame for the window, and not for each drawing.
    ///
    /// **What is being typed is sent first**: a close from the desktop's frame or Alt+F4 finds the drawing changed, and asks. **A close while
    /// another question is on the screen is held back** (the person answers that one), and not asked about on top of it: any card of the saving flow
    /// ([`DiacraftApp::a_card_waits`]), the question about unsaved changes too, since a card keeps the place, and the roots, it was raised with (a close
    /// card that took its place would take the roots of the frame the person closed in). A close asked for again while one waits for a file asks whether to close without it.
    pub(crate) fn watch_close(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.saving.may_close {
            // Versions of drawings closed without saving are written after the window: it goes from the screen while they are.
            self.hide_while_keeping(ctx);
            return;
        }
        // An Export dialog that was answered just before the close has an export under way.
        self.take_export_answer(ctx);
        if self.ask_to_end_the_wait() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            return;
        }
        if self.quit_requested() {
            // A program's quit ends the typing first, as leaving the box does, and then goes on as for any changed drawing.
            self.commit_pending_text();
            if self.is_writing_a_file() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.wait_for_the_file(ctx);
            }
            return;
        }
        // What is not saved is known when the saves under way have ended.
        if self.saving_now() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !self.a_card_waits() && !self.a_save_closes_the_window() {
                self.forget_close_answers();
                self.wait_for_the_file(ctx);
            }
            return;
        }
        self.finish_typing(Some(ctx));
        if self.has_unsaved_work() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !self.a_card_waits() && !self.save_delivery_pending() {
                self.forget_close_answers();
                self.raise_question(&Then::Close);
            }
        } else if self.is_writing_a_file() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.forget_close_answers();
            self.wait_for_the_file(ctx);
        }
    }

    /// Whether a save, an export or a report is being made, a print is under way, or the browser has not handed over the file of one.
    pub(crate) fn is_writing_a_file(&self) -> bool {
        self.saving_now() || self.is_writing_what_can_be_dropped()
    }

    /// The same but for a save: a close can go without the file or the print.
    fn is_writing_what_can_be_dropped(&self) -> bool {
        self.exporting_now() || self.printing_now() || self.delivery_name().is_some()
    }

    fn file_being_written(&self) -> Option<(String, bool)> {
        if let Some(name) = self.exporting_name() {
            return Some((name.to_owned(), false));
        }
        if let Some(name) = self.printing_name() {
            return Some((name.to_owned(), true));
        }
        self.delivery_name().or_else(|| self.name_being_saved()).map(|name| (name.to_owned(), false))
    }

    /// Before the window closes for good: a close that a failed export or print has called off does not happen, and one with a file or a print being made waits for it. → whether the close is held.
    pub(super) fn hold_close(&mut self, ctx: &Context) -> bool {
        if let Some(words) = self.saving.closing.failed_file.take() {
            // The save that came between may have taken the words off the screen.
            self.opening.banner = Some(words);
            return true;
        }
        if self.is_writing_a_file() {
            self.wait_for_the_file(ctx);
            return true;
        }
        false
    }

    pub(super) fn wait_for_the_file(&mut self, ctx: &Context) {
        let Some((name, printing)) = self.file_being_written() else { return };
        let words = if printing {
            // i18n: {name}: a file's name, or the drawing's.
            tl!("Waiting for {name} to be printed before closing...").replace("{name}", &name)
        } else {
            // i18n: {name}: a file's name.
            tl!("Waiting for {name} to be written before closing...").replace("{name}", &name)
        };
        self.set_work_notice(Work::Close, &words);
        self.saving.closing.waiting = Some(CloseWait { name, revisions: self.drawing_revisions(), program: self.quit_sent, asking: false, printing });
        ctx.request_repaint();
    }

    /// Whether a close waits for a file or a print.
    pub(crate) fn is_waiting_to_close(&self) -> bool {
        self.saving.closing.waiting.is_some()
    }

    /// A close asked for while one waits asks whether to close without the file, but for the file of a save. **The close of `app.quit` is no second press**: the wait is then the program's, which
    /// asks nothing. → whether one was waiting.
    pub(super) fn ask_to_end_the_wait(&mut self) -> bool {
        let (quit_has_come, can_be_dropped) = (self.quit_sent, self.is_writing_what_can_be_dropped());
        let Some(wait) = &mut self.saving.closing.waiting else { return false };
        wait.asking = can_be_dropped && (wait.program || !quit_has_come);
        wait.program |= quit_has_come;
        true
    }

    /// Whether the question about the wait is on the screen.
    pub(crate) fn close_wait_asking(&self) -> bool {
        self.saving.closing.waiting.as_ref().is_some_and(|wait| wait.asking)
    }

    /// The file or print a close waits for was not written, in `words`: the window stays open. When the close is still asking about the drawing, or saving it, it does not happen after that.
    pub(crate) fn call_off_close(&mut self, words: String) {
        // A program's quit that waited is over with the wait, and another can be asked for. Left standing, it would let a later close ask nothing.
        if self.saving.closing.waiting.take().is_some() {
            self.quit_sent = false;
        }
        if self.saving.asking == Some(Then::Close) || self.saving.after == Some(Then::Close) {
            self.saving.closing.failed_file = Some(words);
        }
    }

    /// Whether a program's quit waits for a file.
    pub(super) fn a_quit_waits(&self) -> bool {
        self.saving.closing.waiting.as_ref().is_some_and(|wait| wait.program)
    }

    /// The close that waits does not go on by itself: the save it waited for was refused. → whether it was a person's.
    pub(super) fn let_the_wait_go(&mut self) -> bool {
        let Some(wait) = self.saving.closing.waiting.take() else { return false };
        self.quit_sent = false;
        !wait.program
    }

    /// Goes on with a close that waited, once the file is written or the print ends. Runs before every frame.
    pub(crate) fn advance_close_wait(&mut self, ctx: &Context) {
        let can_be_dropped = self.is_writing_what_can_be_dropped();
        let Some(wait) = &mut self.saving.closing.waiting else { return };
        // The question whether to close without a file goes with the file it was about, though a save still goes on.
        wait.asking &= can_be_dropped;
        let program = wait.program;
        if self.is_writing_a_file() {
            return;
        }
        // A program's quit asks nothing. The person's close waits for what else it would cut short: a question on the screen, a Save dialog, a save handed to the browser.
        let busy = self.a_card_waits() || self.save_dialog_open() || self.save_delivery_pending() || self.saving.after.is_some();
        if !program && busy {
            return;
        }
        let Some(wait) = self.saving.closing.waiting.take() else { return };
        if wait.program {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        self.commit_pending_text();
        // Edits made while the window waited are not covered by an answer given before them.
        if self.drawing_revisions() != wait.revisions {
            self.forget_close_answers();
        }
        self.ask_on(ctx, Then::Close);
    }

    /// "name is still being written. Close without it?" or, for a print, "name is still being printed. Close without it?": Wait, the default, or Close.
    pub(crate) fn close_wait_prompt(&mut self, ctx: &Context, t: Tokens) {
        let Some((name, printing)) = self.saving.closing.waiting.as_ref().filter(|wait| wait.asking).map(|wait| (wait.name.clone(), wait.printing))
        else {
            return;
        };
        let (heading, detail) = if printing {
            (
                // i18n: {name}: a file's name, or the drawing's.
                tl!("{name} is still being printed. Close without it?").replace("{name}", &name),
                tl!(
                    // i18n: What the two buttons of the question do, while a print is made.
                    "Wait keeps DiaCraft open until the print ends, and then closes it. Close stops the print: a PDF is not written, a file of that name stays as it was, and nothing more is sent to the printer."
                ),
            )
        } else {
            (
                // i18n: {name}: a file's name.
                tl!("{name} is still being written. Close without it?").replace("{name}", &name),
                tl!(
                    // i18n: What the two buttons of the question do, while a file is written.
                    "Wait keeps DiaCraft open until the file is written, and then closes it. Close drops the file: a file of that name stays as it was."
                ),
            )
        };
        let card = Card {
            id: "card_close_wait",
            heading: &heading,
            detail,
            buttons: &[(tl!("Wait"), "closewait.wait", true), (tl!("Close"), "closewait.close", true)],
            cancel: 0,
            enter: true,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        if let Some(wait) = &mut self.saving.closing.waiting {
            wait.asking = false;
        }
        // A write that has begun is not cut off: it ends by itself, and the window closes when it has.
        if answer != 0 {
            let ended = if printing { self.drop_print() } else { self.drop_export() };
            if ended {
                self.advance_close_wait(ctx);
            }
        }
    }
}
