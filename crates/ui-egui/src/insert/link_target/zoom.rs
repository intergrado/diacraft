//! One item of the Zoom list.

use diacraft_i18n::{context_text, n_, tl};

/// One item of the Zoom list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Zoom {
    /// The follow keeps the view's zoom.
    Default,
    /// The follow shows the page at this percentage.
    Percent(u16),
    /// A choice whose `ExtraInfo` has not been read: listed greyed.
    NotRead(&'static str),
}

impl Zoom {
    pub(super) fn label(self) -> String {
        match self {
            Zoom::Default => n_!("Default Zoom").to_owned(),
            Zoom::Percent(n) => format!("{n}%"),
            Zoom::NotRead(words) => words.to_owned(),
        }
    }

    /// The item as the list draws it; [`Self::label`] is what the window state and tests read.
    pub(super) fn shown(self) -> String {
        match self {
            Zoom::Default => tl!("Default Zoom").to_owned(),
            Zoom::Percent(_) => self.label(),
            Zoom::NotRead(words) => context_text("dialog.hyperlink", words).to_owned(),
        }
    }

    pub(super) fn available(self) -> bool {
        !matches!(self, Zoom::NotRead(_))
    }
}
