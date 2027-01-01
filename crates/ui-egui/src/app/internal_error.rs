//! The notice of a part of the window that failed under the panic guard: one whole sentence for each part.

use diacraft_i18n::{filled, tl};

use crate::DiacraftApp;

impl DiacraftApp {
    /// Runs `f` with the session's index of its pages in use, so that what a frame asks of shapes by their `ID`s costs what an edit changed and not the page.
    pub(super) fn with_page_index<T>(&mut self, f: impl FnOnce(&mut DiacraftApp) -> T) -> T {
        let _questions = self.session.page_questions();
        f(self)
    }
}

/// What the status bar says of a panic with the words `msg` in the part `what`, a key of the guard's caller.
pub(super) fn notice(what: &str, msg: &str) -> String {
    let form = match what {
        // i18n: {msg}: what the program said, in English. The control channel lets another program drive the window.
        "control" => tl!("internal error in the control channel: {msg} (the window carries on; please report this bug)"),
        // i18n: {msg}: what the program said, in English. Touch is input from a touch screen.
        "touch" => tl!("internal error in the touch: {msg} (the window carries on; please report this bug)"),
        // i18n: {msg}: what the program said, in English. KeyTips are the letters that pick a command of the ribbon by keyboard.
        "keytips" => tl!("internal error in the keytips: {msg} (the window carries on; please report this bug)"),
        // i18n: {msg}: what the program said, in English. The mini toolbar is the small toolbar beside a selection.
        "mini" => tl!("internal error in the mini toolbar: {msg} (the window carries on; please report this bug)"),
        // i18n: {msg}: what the program said, in English. The drawing keys are the keys that move and edit shapes.
        "keys" => tl!("internal error in the drawing keys: {msg} (the window carries on; please report this bug)"),
        // i18n: {msg}: what the program said, in English.
        _ => tl!("internal error in the window: {msg} (the window carries on; please report this bug)"),
    };
    filled(form, &[("msg", msg)])
}
