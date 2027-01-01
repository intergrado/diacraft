//! What the button of the block took out of the drawing, and the line that tells it.

use diacraft_i18n::{filled, tl, tn};

/// What was taken out, told until the page is left or the drawing changes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Taken {
    /// How many elements held settings, and how many details.
    pub(super) settings: u64,
    pub(super) details: u64,
    /// The window's generation and the drawing's revision after the step.
    pub(super) at: (u64, u64),
    /// The pass of the window that last showed it.
    pub(super) pass: u64,
}

impl Taken {
    /// What was taken out, in one line.
    pub(super) fn words(self) -> String {
        if self.details == 0 {
            return tn!(self.settings, "Taken out of {n} element. Undo brings them back.", "Taken out of {n} elements. Undo brings them back.");
        }
        let settings = (self.settings > 0).then(|| tn!(self.settings, "settings of {n} element", "settings of {n} elements"));
        let details = tn!(self.details, "details of {n} element", "details of {n} elements");
        let parts: Vec<String> = settings.into_iter().chain([details]).collect();
        filled(tl!("Taken out: {parts}. Undo brings them back."), &[("parts", &parts.join(", "))])
    }
}
