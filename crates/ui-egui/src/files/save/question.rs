//! The words of the question of a close: what it asks, why, and what its three buttons say.

use diacraft_engine::shown;
use diacraft_i18n::{filled, tc, tl};

use super::Then;
use super::close::Subject;
use crate::app::DiacraftApp;

/// The most characters of a drawing's name that the question shows.
const NAME_SHOWN: usize = 200;

/// The question, as its card shows it. The first button keeps the changes, the second lets them go and the third calls the close off.
pub(super) struct Question {
    /// The id of the card, by which the help knows it.
    pub(super) id: &'static str,
    pub(super) heading: String,
    pub(super) detail: String,
    pub(super) buttons: [&'static str; 3],
}

impl DiacraftApp {
    /// What is asked of `about` before `then`.
    pub(super) fn question_of(&self, then: &Then, about: &Subject) -> Question {
        match about {
            Subject::Master { id, title } => {
                let name = self.session.master_window_name(id).unwrap_or_else(|| self.master_window_read(id, title));
                question_of_master(then, &name)
            }
            Subject::Stencil { title, .. } => {
                let detail = with_reason(then, tl!("Changes that are not saved will be lost."));
                unsaved(filled(tl!("Do you want to save changes to {title}?"), &[("title", title)]), detail, tc!("command", "Save"))
            }
            // The drawing's changes are what the question is about, whichever window is in front.
            Subject::Drawing => self.question_of_drawing(then, &shown(&self.drawing_name(), NAME_SHOWN)),
        }
    }

    fn question_of_drawing(&self, then: &Then, name: &str) -> Question {
        // The drawing's own file cannot hold all of it: no save into that file saves the rest.
        if self.lacks_drawn() {
            // i18n: {words}: why the question is asked, a sentence.
            let detail = tl!("{words} Some of this drawing is not in its file. Save the drawing as another type of file to keep all of it.");
            let detail = filled(detail, &[("words", then.reason().unwrap_or_default())]);
            return unsaved(filled(tl!("Do you want to save all of {name}?"), &[("name", name)]), detail, tl!("Save As..."));
        }
        let detail = with_reason(then, self.unsaved_changes_words());
        unsaved(filled(tl!("Do you want to save changes to {name}?"), &[("name", name)]), detail, tc!("command", "Save"))
    }
}

/// The question about the changes of a drawing or of a stencil, whose first button is `save`.
fn unsaved(heading: String, detail: String, save: &'static str) -> Question {
    Question { id: "card_unsaved", heading, detail, buttons: [save, tl!("Don't Save"), tl!("Cancel")] }
}

/// The question about the changes in the window of the master `name`.
fn question_of_master(then: &Then, name: &str) -> Question {
    // i18n: Asked when the window in which a master is edited closes. A master is the pattern that the shapes dropped from a stencil are made from. {name}: the master's name.
    let heading = filled(tl!("Update {name} and the shapes that use it?"), &[("name", name)]);
    // i18n: What the button No does in the question whether to update a master. "No" is the word on the button.
    let detail = with_reason(then, tl!("No closes the window and drops its changes."));
    Question { id: "card_update_master", heading, detail, buttons: [tl!("Yes"), tl!("No"), tl!("Cancel")] }
}

/// `words` after the reason why `then` asks, where it has one.
fn with_reason(then: &Then, words: &str) -> String {
    then.reason().map_or_else(|| words.to_owned(), |reason| format!("{reason} {words}"))
}
