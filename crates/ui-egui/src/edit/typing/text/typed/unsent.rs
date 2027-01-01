//! The words of the open box that the drawing does not have, for a recovery copy: whether there are any, and a trial copy of the session with them sent into it as leaving the box would send them.
//! The box stays open, and nothing of the window's session moves.

use std::any::Any;
use std::sync::{Arc, Weak};

use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use serde_json::Value;

use super::outlet::{Outlet, make_new_box, send_words};
use crate::app::DiacraftApp;
use crate::edit::typing::text::TextEditing;

/// A copy of the session that the commands of a box are tried on: what a command of the window does with them it does here too, but for what it shows.
struct Trial<'a> {
    app: &'a DiacraftApp,
    session: Session,
}

impl DiacraftApp {
    /// The box that holds words or formats the drawing does not have: none for a box that shows the text for reading only.
    fn box_to_send(&self) -> Option<&TextEditing> {
        self.ui.edit.text.as_ref().filter(|editing| !editing.review && editing.changed())
    }

    /// The state of the words of the open box, which changes with each change of them: none where the box holds nothing the drawing lacks.
    pub(crate) fn unsent_words(&self) -> Option<Weak<dyn Any + Send + Sync>> {
        let words = Arc::downgrade(self.box_to_send()?.typed.changes());
        Some(words)
    }

    /// A copy of the session with the words of the open box sent into it: none where the box holds nothing the drawing lacks, or no copy can be made. A command that would be refused
    /// leaves the copy without them.
    pub(crate) fn session_with_unsent_words(&self) -> Option<Session> {
        let editing = self.box_to_send()?;
        let mut trial = Trial { app: self, session: self.session.recovery_trial()? };
        let (page, whole, steps) = (editing.page, editing.typed.changes(), editing.typed.steps());
        let mut left = steps.iter();
        let id = match editing.new {
            Some(new) => {
                let first = left.next().map_or(&**whole, |step| &step.changes);
                match make_new_box(&mut trial, page, new, first) {
                    Some(id) => id,
                    // A box that would not be made leaves the drawing as it is.
                    None => return Some(trial.session),
                }
            }
            None => editing.id,
        };
        send_words(&mut trial, (page, id), left, steps.is_empty() && editing.new.is_none(), whole);
        Some(trial.session)
    }
}

impl Outlet for Trial<'_> {
    fn shown(&self, page: u32, id: u32) -> Option<String> {
        self.session.document().and_then(|doc| shown_text_view(doc, page, id)).map(|view| view.chars)
    }

    /// Nothing is said of a refusal: the copy then holds the drawing without the words.
    fn try_send(&mut self, command: &str, params: Value) -> Option<Value> {
        match self.app.in_group_call(command, &params) {
            Some((inside, wrapped)) => self.session.execute(inside, &wrapped),
            None => self.session.execute(command, &params),
        }
        .ok()
    }

    fn send(&mut self, command: &str, params: Value) -> Option<Value> {
        self.try_send(command, params)
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/typed/unsent/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/typed/unsent/seams.rs"]
mod seams;
