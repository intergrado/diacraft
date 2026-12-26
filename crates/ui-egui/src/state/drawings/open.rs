//! New and Open put the drawing in a tab of its own, and the drawing on view stays open with its changes, its master windows and its stencils.
//!
//! **Every New and Open of a person comes through [`DiacraftApp::ask_then`]**, whichever control it was, and none of them asks a question, since nothing is lost. The drawing a start makes gives way
//! while nobody has touched it ([`DiacraftApp::gives_way`]), so that no empty tab is left. `file.new` and `file.open` of a program put their drawing in the place of the one in front; its command
//! for a tab is `window.openDrawing` (`open_command.rs`). Reading a file is `files/file_open.rs`'s.

use diacraft_engine::startup_wizard::Prepared;
use diacraft_engine::{EngineError, Session};
use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::files::save::Then;
use crate::host::stencil_host::MOST_RERUNS;

/// The engine's command that makes a drawing.
const NEW: &str = "file.new";

/// Where a drawing that is made or read goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// In the place of the drawing in front, which goes with its changes: `file.new` and `file.open` of a program.
    Front,
    /// In a tab of its own, in front. The start's drawing that nobody touched, and a window with no drawing, give way to it.
    Tab,
}

impl DiacraftApp {
    /// Whether `then`, a New or an Open of a person, goes ahead now. What is typed is sent first to the drawing it was typed for, so that a drawing with a change stays. When something holds it
    /// back (a dialog, a save the browser is still writing, twenty open drawings) the person is told in words, and nothing is read or made.
    pub(crate) fn goes_ahead(&mut self, ctx: &Context, then: &Then) -> bool {
        if let Err(why) = self.nothing_holds_back(ctx, then) {
            if let Then::Open(path) = then {
                // The browser staged these bytes for the Open that does not happen.
                self.release_file(path);
            }
            match &mut self.ui.new_page.wizard {
                Some(setup) => setup.error = Some(why),
                None => self.set_notice(&why),
            }
            return false;
        }
        // A file may be open already, which needs no room: the thread that reads it finds that out.
        if matches!(then, Then::Open(_) | Then::OpenRecent(_)) || self.gives_way() {
            return true;
        }
        match self.room_for_another() {
            Ok(()) => true,
            Err(why) => {
                self.say_not_made(why);
                false
            }
        }
    }

    /// Why `then` cannot go ahead now: the save that the browser is still writing, or what is open over the window.
    fn nothing_holds_back(&mut self, ctx: &Context, then: &Then) -> Result<(), String> {
        if let Some(words) = self.browser_is_saving() {
            return Err(words);
        }
        self.finish_typing(Some(ctx));
        // The setup that is finished is the one dialog that may be up: it ends with the drawing it makes.
        let setup = if matches!(then, Then::FinishWizard(_)) { self.ui.new_page.wizard.take() } else { None };
        let clear = self.switch_verdict();
        if setup.is_some() {
            self.ui.new_page.wizard = setup;
        }
        clear
    }

    /// Says why a drawing was not made: in the setup of a template that waits for it, which covers the message over the drawing, and else in that message, which stands over the File view too.
    fn say_not_made(&mut self, why: String) {
        match &mut self.ui.new_page.wizard {
            Some(setup) => setup.error = Some(why),
            None => self.opening.banner = Some(why),
        }
    }

    /// The person's New: a drawing made by `file.new` with `params`, in a tab of its own. When it is refused no tab is left, and the words are shown. → the engine's answer.
    pub(crate) fn new_drawing(&mut self, params: &Value) -> Option<Value> {
        match self.new_in_a_tab(params) {
            Ok(made) => Some(made),
            // The card says what it waits for.
            Err(EngineError::NotLoaded { .. }) if self.is_gathering_stencils() => None,
            Err(error) => {
                self.say_not_made(crate::commands::refusal::refusal_words(&error));
                None
            }
        }
    }

    /// Makes a drawing with `file.new` and `params` in a session with the person's settings, and shows it in a tab of its own. → the engine's answer. In the browser a template whose stencils'
    /// files are not here waits for them, with the card, and is made when they have come.
    pub(crate) fn new_in_a_tab(&mut self, params: &Value) -> diacraft_engine::Result<Value> {
        if self.gives_way() {
            return self.execute(NEW, params);
        }
        self.switch_verdict().and_then(|()| self.room_for_another()).map_err(no_tab)?;
        let mut session = self.session_beside();
        let made = session.execute(NEW, params);
        if let Err(EngineError::NotLoaded { stencil, .. }) = &made
            && self.has_stencil_host()
            && self.ui.stencil_files.rerun < MOST_RERUNS
        {
            self.gather_for_new(params, stencil);
        }
        let made = made?;
        self.show_made(session, &made)?;
        Ok(made)
    }

    /// Shows the drawing that the setup of a template made, where New puts one. → the engine's answer to `file.new`.
    pub(crate) fn show_prepared(&mut self, ready: Prepared) -> diacraft_engine::Result<Value> {
        if self.gives_way() {
            let made = self.session.accept_wizard(ready)?;
            self.new_drawing_took_over(&made);
            return Ok(made);
        }
        let mut session = self.session_beside();
        let made = session.accept_wizard(ready)?;
        self.show_made(session, &made)?;
        Ok(made)
    }

    /// `file.new` put a new drawing in the place of the one in front: `made` is its answer.
    pub(crate) fn new_drawing_took_over(&mut self, made: &Value) {
        // The files of the drawing that was replaced are not fetched for it any more.
        self.forget_prefetch();
        self.drawings.number_another();
        self.began_new_drawing(made);
    }

    /// A file took the place of the drawing in front. A template makes a new unnamed drawing, and is counted as one: whether it came by `file.open` of a template file or by `file.new` with a
    /// template that is a file. A file that is not a template has the name of its file.
    pub(crate) fn count_a_new_drawing(&mut self, result: &Value) {
        let new_from_template = result.get("file").and_then(|file| file.get("new_from_template")).and_then(Value::as_bool) == Some(true);
        if new_from_template || result.get("template").is_some() {
            self.drawings.number_another();
        }
    }

    /// Adds the number of the drawing in front, as the window's state lists it, to the answer a program is given.
    pub(crate) fn name_the_drawing_in(&self, answer: &mut Value) {
        if let (Some(answer), Some(number)) = (answer.as_object_mut(), self.drawings.held_number()) {
            answer.insert("drawing".to_owned(), number.into());
        }
    }

    /// A session with no drawing and the person's settings, for a drawing that comes beside the others.
    fn session_beside(&self) -> Session {
        let mut session = Session::new();
        session.take_person_settings_from(&self.session);
        session
    }

    fn show_made(&mut self, session: Session, made: &Value) -> diacraft_engine::Result<()> {
        self.add_drawing(session).map_err(no_tab)?;
        self.began_new_drawing(made);
        Ok(())
    }
}

/// The refusal of a New that no tab can be added for: `reason` says why.
fn no_tab(reason: String) -> EngineError {
    EngineError::Disabled { cmd: NEW.to_owned(), reason }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/open/tests.rs"]
mod tests;
