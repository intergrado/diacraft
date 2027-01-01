//! The question before a master that shapes use is taken away: OK deletes it and keeps the shapes as plain shapes.

use diacraft_engine::shown;
use diacraft_i18n::{tl, tn};
use egui::Context;

use super::master_actions::DOCUMENT;
use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

/// The most characters of a master's name in the question.
const SHOWN_NAME: usize = 64;

/// The question while it waits.
#[derive(Clone, Debug)]
pub(crate) struct DeleteQuestion {
    /// The stencil and the masters it asks about, as the commands name them.
    stencil: String,
    masters: Vec<String>,
    /// The name of the first of them.
    name: String,
    /// How many shapes use them.
    shapes: u64,
    how: Removal,
    /// Whether the card has not been drawn yet: it takes the keyboard from what had it.
    fresh: bool,
}

/// By what a person takes a master away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Removal {
    /// Cut: the masters go to the clipboard, in one step, Cut.
    Cut,
    /// Delete Master of the menu.
    Menu,
    /// The Delete key, whose step is named Delete.
    Key,
    /// Delete Master of a menu outside the Shapes window, which keeps the keyboard where it is.
    Elsewhere,
}

impl DeleteQuestion {
    pub(super) fn new(stencil: &str, masters: Vec<String>, name: &str, shapes: u64, how: Removal) -> DeleteQuestion {
        DeleteQuestion { stencil: stencil.to_owned(), masters, name: shown(name, SHOWN_NAME), shapes, how, fresh: true }
    }

    /// The question, in the words of one master or of several, in a drawing or in a stencil.
    fn words(&self) -> String {
        let n = self.shapes;
        let one = self.masters.len() == 1;
        let words = if self.stencil == DOCUMENT {
            if one {
                tn!(
                    n,
                    "{name} is used by {n} shape in this drawing. Delete the master and keep it as a plain shape?",
                    "{name} is used by {n} shapes in this drawing. Delete the master and keep them as plain shapes?"
                )
            } else {
                tn!(
                    n,
                    "These masters are used by {n} shape in this drawing. Delete the masters and keep it as a plain shape?",
                    "These masters are used by {n} shapes in this drawing. Delete the masters and keep them as plain shapes?"
                )
            }
        } else if one {
            tn!(
                n,
                "{name} is used by {n} shape in this stencil. Delete the master and keep it as a plain shape?",
                "{name} is used by {n} shapes in this stencil. Delete the master and keep them as plain shapes?"
            )
        } else {
            tn!(
                n,
                "These masters are used by {n} shape in this stencil. Delete the masters and keep it as a plain shape?",
                "These masters are used by {n} shapes in this stencil. Delete the masters and keep them as plain shapes?"
            )
        };
        words.replace("{name}", &self.name)
    }
}

impl DiacraftApp {
    /// Draws the card while a question waits. A master that is gone takes its question with it.
    pub(crate) fn master_delete_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut question) = self.ui.stencils.delete_question.take() else { return };
        if !question.masters.iter().all(|id| self.master_held(&question.stencil, id).is_some()) {
            return;
        }
        if std::mem::take(&mut question.fresh) {
            ctx.memory_mut(|m| {
                if let Some(held) = m.focused() {
                    m.surrender_focus(held);
                }
            });
        }
        let heading = question.words();
        let buttons = [(tl!("OK"), "master.delete.ok", true), (tl!("Cancel"), "master.delete.cancel", true)];
        let card = Card { id: "card_delete_master", heading: &heading, detail: "", buttons: &buttons, cancel: 1, enter: true };
        match self.show_card(ctx, t, &card) {
            Some(0) => self.remove_now(&question.stencil, &question.masters, question.how),
            Some(_) => {}
            None => self.ui.stencils.delete_question = Some(question),
        }
    }
}
