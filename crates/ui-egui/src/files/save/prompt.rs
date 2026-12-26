//! The question about unsaved changes, over the window: Save, Don't Save or Cancel, before a close throws changes away.

use diacraft_engine::shown;
use diacraft_i18n::{filled, tc, tl};
use egui::Context;

use super::close;
use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The question about unsaved changes, over the window: three buttons, and a shade behind it that nothing under takes the pointer through.
    pub(crate) fn save_prompt(&mut self, ctx: &Context, t: Tokens) {
        let Some(then) = self.saving.asking.clone() else { return };
        let about = self.saving.closing.about.clone();
        // The drawing's changes are what the question is about, whichever window is in front.
        let (name, words) = (shown(&self.drawing_name(), 200), then.reason());
        // The drawing's own file cannot hold all of it: no save into that file saves the rest.
        let not_all = about == close::Subject::Drawing && self.lacks_drawn();
        let (heading, detail) = if let close::Subject::Master { title, .. } | close::Subject::Stencil { title, .. } = &about {
            DiacraftApp::side_question(title, words)
        } else if not_all {
            // i18n: {words}: why the question is asked, a sentence.
            let detail = tl!("{words} Some of this drawing is not in its file. Save the drawing as another type of file to keep all of it.");
            (filled(tl!("Do you want to save all of {name}?"), &[("name", &name)]), filled(detail, &[("words", words)]))
        } else {
            (filled(tl!("Do you want to save changes to {name}?"), &[("name", &name)]), format!("{words} {}", self.unsaved_changes_words()))
        };
        let save = if not_all { tl!("Save As...") } else { tc!("command", "Save") };
        let card = Card {
            id: "card_unsaved",
            heading: &heading,
            detail: &detail,
            buttons: &[(save, "prompt.save", true), (tl!("Don't Save"), "prompt.dont_save", true), (tl!("Cancel"), "prompt.cancel", true)],
            cancel: 2,
        };
        match self.show_card(ctx, t, &card) {
            Some(0) => match about {
                close::Subject::Drawing => self.answer_save(ctx),
                close::Subject::Master { id, title } => self.answer_master_save(ctx, &id, &title),
                close::Subject::Stencil { id, .. } => self.answer_stencil_save(ctx, &id),
            },
            Some(1) => self.discard_and_go_on(ctx),
            Some(_) => self.call_off_the_question(),
            None => {}
        }
    }
}
