//! The question of a close, over the window: whether to keep the changes that it would throw away. Its words are in `question.rs`.

use egui::Context;

use super::close::Subject;
use super::question::Question;
use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The question about unsaved changes, over the window: three buttons, and a shade behind it that nothing under takes the pointer through.
    pub(crate) fn save_prompt(&mut self, ctx: &Context, t: Tokens) {
        let Some(then) = self.saving.asking.clone() else { return };
        let about = self.saving.closing.about.clone();
        if !self.is_open_still(&about) {
            // A program closed what the question is about: nothing is sent for it, and the close goes on to what is left.
            self.saving.asking = None;
            self.ask_on(ctx, then);
            return;
        }
        let Question { id, heading, detail, buttons: [keep, drop, cancel] } = self.question_of(&then, &about);
        let card = Card {
            id,
            heading: &heading,
            detail: &detail,
            buttons: &[(keep, "prompt.save", true), (drop, "prompt.dont_save", true), (cancel, "prompt.cancel", true)],
            cancel: 2,
            enter: true,
        };
        match self.show_card(ctx, t, &card) {
            Some(0) => match about {
                Subject::Drawing => self.answer_save(ctx),
                Subject::Master { id, title } => self.answer_master_save(ctx, &id, &title),
                Subject::Stencil { id, .. } => self.answer_stencil_save(ctx, &id),
            },
            Some(1) => self.discard_and_go_on(ctx),
            Some(_) => self.call_off_the_question(),
            None => {}
        }
    }

    /// Whether what a question is about is open still.
    fn is_open_still(&self, about: &Subject) -> bool {
        match about {
            Subject::Drawing => true,
            Subject::Master { id, .. } => self.session.master_windows().any(|window| window.id == *id),
            Subject::Stencil { id, .. } => self.session.editable_stencils().any(|stencil| stencil.id == *id),
        }
    }
}
