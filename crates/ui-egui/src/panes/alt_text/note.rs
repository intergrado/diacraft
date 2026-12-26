//! What the line under a box says of where its text comes from.

use diacraft_i18n::{n_, text};

/// Where the text of a box comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// The shape inherits its master's text. The master's name is held when one shape is read and the master has a name.
    Inherited(Option<String>),
    /// A formula sets the text.
    Formula,
}

impl Note {
    /// The line in English, which the window state says.
    pub(super) fn english(&self) -> String {
        self.named(self.form())
    }

    /// The line as the pane draws it, in the words of the display language.
    pub(super) fn shown(&self) -> String {
        self.named(text(self.form()))
    }

    fn form(&self) -> &'static str {
        match self {
            Note::Inherited(Some(_)) => n_!("Inherited from the master \"{name}\". Type to replace it."),
            Note::Inherited(None) => n_!("Inherited from the master. Type to replace it."),
            Note::Formula => n_!("A formula sets this text. Typing replaces it with the text typed."),
        }
    }

    /// `form` with the master's name in its place.
    fn named(&self, form: &str) -> String {
        match self {
            Note::Inherited(Some(name)) => form.replace("{name}", name),
            _ => form.to_owned(),
        }
    }
}
